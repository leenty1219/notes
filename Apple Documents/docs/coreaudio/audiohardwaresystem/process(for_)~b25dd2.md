---
title: "process(for:)"
path: /documentation/coreaudio/audiohardwaresystem/process(for:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwaresystem/process(for:)
kind: method
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# process(for:)

*Instance Method*

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func process(for PID: pid_t) throws -> AudioHardwareProcess?
```

## Parameters

- `PID`: A pid_t representing the PID of the process object to obtain.

## Return Value

The AudioHardwareProcess that corresponds with the given PID, or nil if the PID does not correspond with any process object.
