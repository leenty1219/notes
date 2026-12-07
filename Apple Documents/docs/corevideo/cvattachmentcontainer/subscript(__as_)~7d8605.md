---
title: "subscript(_:as:)"
path: /documentation/corevideo/cvattachmentcontainer/subscript(_:as:)
url: https://developer.apple.com/documentation/corevideo/cvattachmentcontainer/subscript(_:as:)
kind: subscript
module: Core Video
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# subscript(_:as:)

*Instance Subscript*

Get or set attachment value associated with a string key

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
subscript<Value>(rawKey: String, as type: Value.Type = Value.self) -> (value: Value, mode: CVAttachmentMode)? where Value : CVAttachmentValueRepresentable { get set }
```
