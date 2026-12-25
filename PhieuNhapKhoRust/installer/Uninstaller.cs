using System;
using System.Diagnostics;
using System.IO;
using System.Reflection;
using Microsoft.Win32;

internal static class Uninstaller
{
    private const string AppName = "Phieu Nhap Kho";
    private const string ExeName = "Phieu_nhap_kho.exe";
    private const string TemplateName = "Thamkhao.xlsx";
    private const string UninstallerName = "Uninstall.exe";
    private const string RegistryPath = @"Software\Microsoft\Windows\CurrentVersion\Uninstall\PhieuNhapKho";

    private static int Main(string[] args)
    {
        bool removePreviews = false;
        bool noCleanup = false;
        foreach (string arg in args)
        {
            if (arg.Equals("/RemovePreviews", StringComparison.OrdinalIgnoreCase))
            {
                removePreviews = true;
            }
            else if (arg.Equals("/NoCleanup", StringComparison.OrdinalIgnoreCase))
            {
                noCleanup = true;
            }
            else if (arg.Equals("/Quiet", StringComparison.OrdinalIgnoreCase))
            {
                // Accepted for compatibility with the Apps > Installed apps entry.
            }
            else
            {
                throw new ArgumentException("Tham số không hợp lệ: " + arg);
            }
        }
        try
        {
            Uninstall(removePreviews);
            if (!noCleanup)
            {
                ScheduleFileDeletion();
            }
            Console.WriteLine("Uninstalled. Preview files were preserved unless /RemovePreviews was specified.");
            return 0;
        }
        catch (Exception error)
        {
            Console.Error.WriteLine("Uninstall failed: " + error.Message);
            return 1;
        }
    }

    private static void Uninstall(bool removePreviews)
    {
        string appDir = AppDomain.CurrentDomain.BaseDirectory.TrimEnd(Path.DirectorySeparatorChar, Path.AltDirectorySeparatorChar);
        string appExe = Path.Combine(appDir, ExeName);
        EnsureNotRunning(appExe);

        RemoveShortcuts(appExe);
        RemoveRegistryEntry(appDir);

        if (removePreviews)
        {
            string previews = Path.Combine(appDir, "previews");
            if (Directory.Exists(previews)) Directory.Delete(previews, true);
        }

        foreach (string name in new[] { ExeName, TemplateName, "Warehouse.ico" })
        {
            string path = Path.Combine(appDir, name);
            if (File.Exists(path)) File.Delete(path);
        }
    }

    private static void ScheduleFileDeletion()
    {
        string uninstaller = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, UninstallerName);
        string script = Path.Combine(Path.GetTempPath(), "PhieuNhapKhoCleanup-" + Guid.NewGuid().ToString("N") + ".cmd");
        File.WriteAllText(script,
            "@echo off\r\n" +
            "ping 127.0.0.1 -n 2 -w 1000 >nul\r\n" +
            "del /q /f \"" + uninstaller + "\" >nul\r\n" +
            "del /q /f \"" + script + "\" >nul\r\n");
        ProcessStartInfo start = new ProcessStartInfo
        {
            FileName = "cmd.exe",
            Arguments = "/d /c \"" + script + "\"",
            CreateNoWindow = true,
            UseShellExecute = false,
            WindowStyle = ProcessWindowStyle.Hidden
        };
        Process.Start(start);
    }

    private static void EnsureNotRunning(string appExe)
    {
        foreach (Process process in Process.GetProcessesByName(Path.GetFileNameWithoutExtension(ExeName)))
        {
            try
            {
                if (process.MainModule != null &&
                    string.Equals(process.MainModule.FileName, appExe, StringComparison.OrdinalIgnoreCase))
                {
                    throw new InvalidOperationException("Hãy đóng ứng dụng Phieu Nhap Kho trước khi gỡ cài đặt.");
                }
            }
            catch (InvalidOperationException error)
            {
                if (error.Message.StartsWith("Hãy đóng ứng dụng", StringComparison.Ordinal))
                {
                    throw;
                }
                // A process can exit between GetProcessesByName and reading MainModule.
            }
            catch
            {
                // Some system processes do not expose their module path.
            }
        }
    }

    private static void RemoveShortcuts(string appExe)
    {
        string startMenu = Environment.GetFolderPath(Environment.SpecialFolder.Programs);
        string desktop = Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory);
        RemoveShortcut(Path.Combine(startMenu, AppName + ".lnk"), appExe);
        RemoveShortcut(Path.Combine(desktop, AppName + ".lnk"), appExe);
    }

    private static void RemoveShortcut(string path, string appExe)
    {
        if (!File.Exists(path)) return;
        Type shellType = Type.GetTypeFromProgID("WScript.Shell");
        object shell = Activator.CreateInstance(shellType);
        try
        {
            object shortcut = shellType.InvokeMember(
                "CreateShortcut", BindingFlags.InvokeMethod, null, shell, new object[] { path });
            object target = shortcut.GetType().InvokeMember(
                "TargetPath", BindingFlags.GetProperty, null, shortcut, new object[0]);
            if (string.Equals(Convert.ToString(target), appExe, StringComparison.OrdinalIgnoreCase))
            {
                File.Delete(path);
            }
        }
        finally
        {
            if (shell != null) System.Runtime.InteropServices.Marshal.FinalReleaseComObject(shell);
        }
    }

    private static void RemoveRegistryEntry(string appDir)
    {
        using (RegistryKey key = Registry.CurrentUser.OpenSubKey(RegistryPath, true))
        {
            if (key == null) return;
            object installLocation = key.GetValue("InstallLocation");
            if (string.Equals(Convert.ToString(installLocation), appDir, StringComparison.OrdinalIgnoreCase))
            {
                Registry.CurrentUser.DeleteSubKeyTree(RegistryPath, false);
            }
        }
    }
}
