---
title: "subscript(dynamicMember:)"
path: /documentation/corevideo/cvattachmentcontainer/subscript(dynamicmember:)-3qlmo
url: https://developer.apple.com/documentation/corevideo/cvattachmentcontainer/subscript(dynamicmember:)-3qlmo
kind: subscript
module: Core Video
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# subscript(dynamicMember:)

*Instance Subscript*

Get or set attachment value as a property of this object.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
subscript<ModePreference, Value>(dynamicMember keyPath: KeyPath<Keys.Type, CVAttachmentKeyDefinition<ModePreference, Value>>) -> Value? where ModePreference : CVAttachmentModePreference, Value : CVAttachmentValueRepresentable { get set }
```
