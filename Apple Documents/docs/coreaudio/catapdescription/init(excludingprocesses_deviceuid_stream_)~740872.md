---
title: "init(excludingProcesses:deviceUID:stream:)"
path: /documentation/coreaudio/catapdescription/init(excludingprocesses:deviceuid:stream:)
url: https://developer.apple.com/documentation/coreaudio/catapdescription/init(excludingprocesses:deviceuid:stream:)
kind: init
module: Core Audio
platforms: "macOS 14.0+"
---

# init(excludingProcesses:deviceUID:stream:)

*Initializer*

**Availability:** macOS 14.0+

```swift
convenience init(excludingProcesses processesIDsToExcludeFromTap: [AudioObjectID], deviceUID: String, stream: UInt)
```

## See Also

### Initializers

- [`init()`](init().md)
- [`init(monoGlobalTapButExcludeProcesses:)`](init(monoglobaltapbutexcludeprocesses_)~64b722.md)
- [`init(monoMixdownOfProcesses:)`](init(monomixdownofprocesses_)~fd306c.md)
- [`init(processes:deviceUID:stream:)`](init(processes_deviceuid_stream_)~6b7dc6.md)
- [`init(stereoGlobalTapButExcludeProcesses:)`](init(stereoglobaltapbutexcludeprocesses_)~db83dc.md)
- [`init(stereoMixdownOfProcesses:)`](init(stereomixdownofprocesses_)~4f3a54.md)
