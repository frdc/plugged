# Privacy in the offline fork

The app and the command-line tool inspect hardware through the local operating system. They do not contact the upstream website, check for updates, download executables or publish Fleet reports. A manual device search opens the default browser with the displayed query. The selected search provider receives that text, which can include a model name and USB product and vendor codes. The browser may save it in history. They do not require an account. The USB eject action requests safe removal through the operating system.

## Local data

Device properties can include unique identifiers. Raw properties are visible locally. Settings, user-supplied names, placement keys and event history can also contain identifiers. Keep the settings directory private.

| Platform | Settings directory |
| --- | --- |
| Windows | %APPDATA%\Plugged |
| macOS | ~/Library/Application Support/io.github.TriptoAfsin.Plugged |
| Linux | $XDG_CONFIG_HOME/plugged or ~/.config/plugged |

The event history covers 30 days and can be cleared from the Log tab. Legacy network settings are ignored. Files exported by older versions remain where their owners saved them.

## Reports and external clients

The default JSON report uses temporary references in place of OS device and port identifiers. It omits raw properties, eject targets and the computer name. Reports still contain hardware models, display names, issue descriptions and other details that may identify a person or machine. Review them before sharing.

Full JSON is deliberately private. The app requires confirmation and a new file. The CLI requires `report --json --full`. The report includes the host name, full snapshot with hidden devices, raw properties and potentially unique identifiers. CLI output redirection is controlled by your shell.

Fleet reads selected JSON files once. It stores filenames, paths and issue summaries in memory until cleared or the application exits. There is no directory watcher or automatic report publication. Use trusted local files. The operating system may remember file picker history.

Use local folders for storage. Network-mounted folders, file synchronization and clipboard history are outside the app’s control. The optional MCP command communicates over standard input and output. Keep it disabled for private use. A separate client can forward data to its provider. CLI and MCP device details can include OS identifiers on explicit request.

The build process can fetch packages from crates.io. A vendored build with the Rust toolchain and platform tools installed can compile offline.
