---
title: "withUnsafeMutablePointer(_:)"
path: /documentation/coreaudio/managedaudiochannellayout/withunsafemutablepointer(_:)
url: https://developer.apple.com/documentation/coreaudio/managedaudiochannellayout/withunsafemutablepointer(_:)
kind: method
module: Core Audio
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS, watchOS 6.0+"
---

# withUnsafeMutablePointer(_:)

*Instance Method*

Calls a closure with a mutable pointer to the backing `AudioChannelLayout`.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS, watchOS 6.0+

```swift
mutating func withUnsafeMutablePointer<Result>(_ body: (UnsafeMutablePointer<AudioChannelLayout>) throws -> Result) rethrows -> Result
```

## Parameters

- `body`: A closure that is called with a mutable pointer to the backing `AudioChannelLayout`.

## Discussion

It is invalid to increase mNumberChannelDescriptions.
