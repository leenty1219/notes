---
title: "init(processes:deviceUID:stream:)"
path: /documentation/coreaudio/catapdescription/init(processes:deviceuid:stream:)
url: https://developer.apple.com/documentation/coreaudio/catapdescription/init(processes:deviceuid:stream:)
kind: init
module: Core Audio
platforms: "macOS 14.0+"
---

# init(processes:deviceUID:stream:)

*Initializer*

**Availability:** macOS 14.0+

```swift
convenience init(processes processesIDsToIncludeInTap: [AudioObjectID], deviceUID: String, stream: UInt)
```

## See Also

### Initializers

- [`init()`](init().md)
- [`init(excludingProcesses:deviceUID:stream:)`](init(excludingprocesses_deviceuid_stream_)~740872.md)
- [`init(monoGlobalTapButExcludeProcesses:)`](init(monoglobaltapbutexcludeprocesses_)~64b722.md)
- [`init(monoMixdownOfProcesses:)`](init(monomixdownofprocesses_)~fd306c.md)
- [`init(stereoGlobalTapButExcludeProcesses:)`](init(stereoglobaltapbutexcludeprocesses_)~db83dc.md)
- [`init(stereoMixdownOfProcesses:)`](init(stereomixdownofprocesses_)~4f3a54.md)
