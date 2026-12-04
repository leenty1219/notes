---
title: "copy(with:)"
path: /documentation/avfoundation/avplayeritem/copy(with:)
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/copy(with:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# copy(with:)

*Instance Method*

Creates a copy of the object with the specified zone.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
nonisolated func copy(with zone: NSZone? = nil) -> Any
```

## Parameters

- `zone`: The system ignores this parameter.

## Return Value

A copy of the original asset instance.

## See Also

### Copying an player item

- [`copy()`](copy().md) — Creates a copy of the object.
