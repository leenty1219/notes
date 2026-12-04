---
title: "conformedCaption(for:)"
path: /documentation/avfoundation/avcaptionformatconformer/conformedcaption(for:)
url: https://developer.apple.com/documentation/avfoundation/avcaptionformatconformer/conformedcaption(for:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# conformedCaption(for:)

*Instance Method*

Creates a caption that conforms to a specific format.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
func conformedCaption(for caption: AVCaption) throws -> AVCaption
```

## Parameters

- `caption`: The caption to conform.

## Return Value

A caption that conforms to the defined caption format.

## See Also

### Conforming captions

- [`conformsCaptionsToTimeRange`](conformscaptionstotimerange.md) — A Boolean value that indicates whether to conform the time range of a canonical caption.
