$ErrorActionPreference = "Stop"

function Invoke-Checked {
    param(
        [Parameter(Mandatory = $true)]
        [scriptblock] $Command
    )

    & $Command
    if ($LASTEXITCODE -ne 0) {
        throw "Command failed with exit code ${LASTEXITCODE}: $Command"
    }
}

Invoke-Checked { cargo fmt --all --check }
Invoke-Checked { cargo test --workspace }
Invoke-Checked { cargo clippy --workspace --all-targets -- -D warnings }
Invoke-Checked { cargo run -p chemsema-nmr-cli -- validate-rules rules/manifest.v1.json }
Invoke-Checked { cargo run -p chemsema-nmr-cli -- validate-request fixtures/requests/methane-13c.json }
Invoke-Checked { cargo run -p chemsema-nmr-cli -- capabilities --pretty }
