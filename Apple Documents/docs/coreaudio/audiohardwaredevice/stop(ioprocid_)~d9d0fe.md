---
title: "stop(IOProcID:)"
path: /documentation/coreaudio/audiohardwaredevice/stop(ioprocid:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwaredevice/stop(ioprocid:)
kind: method
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# stop(IOProcID:)

*Instance Method*

Stops IO for the given AudioDeviceIOProcID.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func stop(IOProcID: AudioDeviceIOProcID? = nil) throws
```

## Parameters

- `IOProcID`: The AudioDeviceIOProcID to stop. This can be nil to stop the hardware if a call to start was made with a nil IOProcID.
