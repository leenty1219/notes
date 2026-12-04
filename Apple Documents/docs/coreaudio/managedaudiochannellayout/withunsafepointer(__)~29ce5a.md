---
title: "withUnsafePointer(_:)"
path: /documentation/coreaudio/managedaudiochannellayout/withunsafepointer(_:)
url: https://developer.apple.com/documentation/coreaudio/managedaudiochannellayout/withunsafepointer(_:)
kind: method
module: Core Audio
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS, watchOS 6.0+"
---

# withUnsafePointer(_:)

*Instance Method*

Calls a closure with a pointer to the backing `AudioChannelLayout`.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS, watchOS 6.0+

```swift
func withUnsafePointer<Result>(_ body: (UnsafePointer<AudioChannelLayout>) throws -> Result) rethrows -> Result
```

## Parameters

- `body`: A closure that is called with a pointer to the backing `AudioChannelLayout`.
