using System;
using System.Diagnostics;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;
using Microsoft.Win32;

internal static class Installer
{
    private const string AppName = "Phieu Nhap Kho";
    private const string ExeName = "Phieu_nhap_kho.exe";
    private const string TemplateName = "Thamkhao.xlsx";
    private const string UninstallerName = "Uninstall.exe";
    private const string RegistryPath = @"Software\Microsoft\Windows\CurrentVersion\Uninstall\PhieuNhapKho";

    private sealed class Options
    {
        public string InstallDir;
        public bool NoShortcuts;
        public bool Quiet;
    }

    private static int Main(string[] args)
    {
        try
        {
            Options options = ParseOptions(args);
            Install(options);
            if (!options.Quiet)
            {
                try
                {
                    Process.Start(Path.Combine(options.InstallDir, ExeName));
                }
                catch
                {
                    // Installation remains successful if the optional launch fails.
                }
                System.Windows.Forms.MessageBox.Show(
                    "Cài đặt Phieu Nhap Kho thành công.\n\nThư mục: " + options.InstallDir,
                    AppName,
                    System.Windows.Forms.MessageBoxButtons.OK,
                    System.Windows.Forms.MessageBoxIcon.Information);
            }
            Console.WriteLine("Installed to: " + options.InstallDir);
            return 0;
        }
        catch (Exception error)
        {
            Console.Error.WriteLine("Installation failed: " + error.Message);
            if (args.Length == 0)
            {
                System.Windows.Forms.MessageBox.Show(
                    error.Message,
                    AppName,
                    System.Windows.Forms.MessageBoxButtons.OK,
                    System.Windows.Forms.MessageBoxIcon.Error);
            }
            return 1;
        }
    }

    private static Options ParseOptions(string[] args)
    {
        Options options = new Options();
        options.InstallDir = Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
            "PhieuNhapKho");
        for (int i = 0; i < args.Length; i++)
        {
            string arg = args[i];
            if (arg.Equals("/NoShortcuts", StringComparison.OrdinalIgnoreCase))
            {
                options.NoShortcuts = true;
            }
            else if (arg.Equals("/Quiet", StringComparison.OrdinalIgnoreCase))
            {
                options.Quiet = true;
            }
            else if (arg.StartsWith("/InstallDir=", StringComparison.OrdinalIgnoreCase))
            {
                options.InstallDir = arg.Substring("/InstallDir=".Length);
            }
            else if (arg.StartsWith("/InstallDir:", StringComparison.OrdinalIgnoreCase))
            {
                options.InstallDir = arg.Substring("/InstallDir:".Length);
            }
            else if (arg.Equals("/InstallDir", StringComparison.OrdinalIgnoreCase) && i + 1 < args.Length)
            {
                options.InstallDir = args[++i];
            }
            else
            {
                throw new ArgumentException("Tham số không hợp lệ: " + arg);
            }
        }
        options.InstallDir = Path.GetFullPath(options.InstallDir);
        return options;
    }

    private static void Install(Options options)
    {
        string appExe = Path.Combine(options.InstallDir, ExeName);
        string template = Path.Combine(options.InstallDir, TemplateName);
        string uninstaller = Path.Combine(options.InstallDir, UninstallerName);
        string icon = Path.Combine(options.InstallDir, "Warehouse.ico");
        EnsureNotRunning(appExe);
        Directory.CreateDirectory(options.InstallDir);

        ExtractReplace("PhieuNhapKhoInstaller.app.exe", appExe);
        if (!File.Exists(template))
        {
            ExtractReplace("PhieuNhapKhoInstaller.template.xlsx", template);
        }
        ExtractReplace("PhieuNhapKhoInstaller.uninstaller.exe", uninstaller);
        ExtractReplace("PhieuNhapKhoInstaller.icon.ico", icon);

        if (!options.NoShortcuts)
        {
            CreateShortcuts(options.InstallDir, appExe, icon);
            WriteUninstallEntry(options.InstallDir, uninstaller);
        }
    }

    private static void ExtractReplace(string resourceName, string destination)
    {
        string temporary = destination + ".new";
        try
        {
            using (Stream input = Assembly.GetExecutingAssembly().GetManifestResourceStream(resourceName))
            {
                if (input == null)
                {
                    throw new InvalidOperationException("Thiếu dữ liệu trong bộ cài: " + resourceName);
                }
                using (FileStream output = new FileStream(temporary, FileMode.Create, FileAccess.Write, FileShare.None))
                {
                    byte[] buffer = new byte[81920];
                    int count;
                    while ((count = input.Read(buffer, 0, buffer.Length)) > 0)
                    {
                        output.Write(buffer, 0, count);
                    }
                }
            }
            if (File.Exists(destination))
            {
                File.Delete(destination);
            }
            File.Move(temporary, destination);
        }
        finally
        {
            if (File.Exists(temporary))
            {
                File.Delete(temporary);
            }
        }
    }

    private static void EnsureNotRunning(string appExe)
    {
        foreach (Process process in Process.GetProcesses())
        {
            try
            {
                if (process.MainModule != null &&
                    string.Equals(process.MainModule.FileName, appExe, StringComparison.OrdinalIgnoreCase))
                {
                    throw new InvalidOperationException("Hãy đóng ứng dụng Phieu Nhap Kho trước khi cài lại.");
                }
            }
            catch (InvalidOperationException error)
            {
                if (error.Message.StartsWith("Hãy đóng ứng dụng", StringComparison.Ordinal))
                {
                    throw;
                }
                // A process can exit between GetProcesses and reading MainModule.
            }
            catch
            {
                // Some system processes do not expose their module path.
            }
        }
    }

    private static void CreateShortcuts(string installDir, string appExe, string icon)
    {
        string startMenu = Environment.GetFolderPath(Environment.SpecialFolder.Programs);
        string desktop = Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory);
        CreateShortcut(Path.Combine(startMenu, AppName + ".lnk"), appExe, installDir, icon);
        CreateShortcut(Path.Combine(desktop, AppName + ".lnk"), appExe, installDir, icon);
    }

    private static void CreateShortcut(string path, string target, string workingDirectory, string icon)
    {
        Type shellType = Type.GetTypeFromProgID("WScript.Shell");
        object shell = Activator.CreateInstance(shellType);
        try
        {
            object shortcut = shellType.InvokeMember(
                "CreateShortcut", BindingFlags.InvokeMethod, null, shell, new object[] { path });
            shortcut.GetType().InvokeMember(
                "TargetPath", BindingFlags.SetProperty, null, shortcut, new object[] { target });
            shortcut.GetType().InvokeMember(
                "WorkingDirectory", BindingFlags.SetProperty, null, shortcut, new object[] { workingDirectory });
            shortcut.GetType().InvokeMember(
                "Description", BindingFlags.SetProperty, null, shortcut, new object[] { AppName });
            shortcut.GetType().InvokeMember(
                "IconLocation", BindingFlags.SetProperty, null, shortcut, new object[] { icon + ",0" });
            shortcut.GetType().InvokeMember(
                "Save", BindingFlags.InvokeMethod, null, shortcut, new object[0]);
        }
        finally
        {
            if (shell != null) Marshal.FinalReleaseComObject(shell);
        }
    }

    private static void WriteUninstallEntry(string installDir, string uninstaller)
    {
        using (RegistryKey key = Registry.CurrentUser.CreateSubKey(RegistryPath))
        {
            key.SetValue("DisplayName", AppName);
            key.SetValue("DisplayVersion", "0.1.0");
            key.SetValue("InstallLocation", installDir);
            key.SetValue("UninstallString", "\"" + uninstaller + "\" /Quiet");
            key.SetValue("NoModify", 1, RegistryValueKind.DWord);
            key.SetValue("NoRepair", 1, RegistryValueKind.DWord);
        }
    }
}
