# Build SquidCinema for Windows

The repository includes `.github/workflows/windows-build.yml`.

1. Push the project to a GitHub repository on `main` or `develop`.
2. Open the repository's **Actions** tab.
3. Select **SquidCinema Windows Build** and open the latest run.
4. Wait for the `Build Windows installer (NSIS)` job to finish successfully.
5. Download the `SquidCinema-0.1.0-Windows-Installer` artifact at the bottom of the run summary.
6. Extract the artifact ZIP; it contains the Windows `.exe` installer.

The workflow builds on a GitHub-hosted Windows runner. It does not publish a public GitHub Release; it uploads a temporary build artifact retained for 14 days.


## Windows MSI icon configuration

The Tauri bundle configuration explicitly includes the icon files under
`src-tauri/icons/`, including `icons/icon.ico`. Keep these files in the repository.
The Windows workflow builds MSI only using `--bundles msi`.
