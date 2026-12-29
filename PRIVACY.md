# Privacy in the offline fork

The app and the command-line tool inspect hardware through the local operating system. They do not contact the upstream website, check for updates, download executables, open web searches, or read or publish Fleet reports. They do not require an account. The USB eject action requests safe removal through the operating system.

## Local data

Device properties can include unique identifiers. Raw properties are visible locally. Settings, user-supplied names, placement keys and event history can also contain identifiers. Keep the settings directory private.

| Platform | Settings directory |
| --- | --- |
| Windows | %APPDATA%\Plugged |
| macOS | ~/Library/Application Support/io.github.TriptoAfsin.Plugged |
| Linux | $XDG_CONFIG_HOME/plugged or ~/.config/plugged |

The event history covers 30 days and can be cleared from the Log tab. Legacy network settings are ignored. Files exported by older versions remain where their owners saved them.

## Reports and external clients

The JSON report uses temporary references in place of OS device and port identifiers. It omits raw properties, eject targets and the computer name. Reports still contain hardware models, display names, issue descriptions and other details that may identify a person or machine. Review them before sharing.

Use local folders for storage. Network-mounted folders, file synchronization and clipboard history are outside the app’s control. The optional MCP command communicates over standard input and output. Keep it disabled for private use. A separate client can forward data to its provider. CLI and MCP device details can include OS identifiers on explicit request.

The build process can fetch packages from crates.io. A vendored build with the Rust toolchain and platform tools installed can compile offline.
