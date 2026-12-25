$env:OPENPLC_E2E_AI_API_KEY = Read-Host "sk-41d39b4787b02458-8bt1zo-2a80fe71"
$env:OPENPLC_E2E_DEBUG_SEAM = "1"
$env:OPENPLC_E2E_AI_BASE_URL = "http://localhost:20128/v1"
$env:OPENPLC_E2E_AI_MODEL = "combo_mini"

$env:OPENPLC_E2E_AI_API_KEY = Read-Host "sk-41d39b4787b02458-8bt1zo-2a80fe71"
$env:OPENPLC_E2E_DEBUG_SEAM = "1"
$env:OPENPLC_E2E_AI_BASE_URL = "http://localhost:20128/v1"
$env:OPENPLC_E2E_AI_MODEL = "combo_mini"

npx playwright test e2e/ai-project-workflow.spec.ts --workers=1 --global-timeout=360000
