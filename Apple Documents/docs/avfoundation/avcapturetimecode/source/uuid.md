---
title: "uuid"
path: /documentation/avfoundation/avcapturetimecode/source/uuid
url: https://developer.apple.com/documentation/avfoundation/avcapturetimecode/source/uuid
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# uuid

*Instance Property*

A unique identifier for the timecode source.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var uuid: UUID { get }
```

## Discussion

The UUID uniquely identifies this timecode source. It is particularly useful when multiple sources of the same type are available, allowing your application to distinguish between them.

> **Note**
>
> This value does not persist across application sessions.

## See Also

### Inspecting the source

- [`displayName`](displayname.md) — The name of the timecode source.
- [`type`](type.md) — The type of timecode source.
