# Packaging Templates

Templates for third-party package managers. Update the pinned `version`, `url`, and SHA-256 digest only **after** a matching GitHub Release tag has been published and verified.

| Platform | Template | Artifact |
| :--- | :--- | :--- |
| Windows (Scoop) | `packaging/scoop/jdeck.json` | Portable ZIP (`JDeck_<ver>_x86_64-pc-windows-msvc_portable_<hash>.zip`) |
| Windows (Winget) | `packaging/winget/ruY9527.JDeck.yaml` | Portable ZIP (`JDeck_<ver>_x86_64-pc-windows-msvc_portable_<hash>.zip`) |
| macOS (Homebrew Cask) | `packaging/homebrew/jdeck.rb` | Universal DMG (`JDeck_<ver>_universal.dmg`) |

> Note: Replace `sha256 :no_check` in `jdeck.rb` with the real SHA-256 from `SHA256SUMS-*.txt` before submitting to a Homebrew tap.
