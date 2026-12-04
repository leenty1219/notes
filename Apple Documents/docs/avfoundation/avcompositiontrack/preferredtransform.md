---
title: "preferredTransform"
path: /documentation/avfoundation/avcompositiontrack/preferredtransform
url: https://developer.apple.com/documentation/avfoundation/avcompositiontrack/preferredtransform
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# preferredTransform

*Instance Property*

The track’s transform preference to apply to its visual content during presentation or processing.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var preferredTransform: CGAffineTransform { get }
```

## Discussion

The value of this property is typically, but not always, [`CGAffineTransformIdentity`](../../coregraphics/cgaffinetransformidentity.md).

## See Also

### Accessing visual characteristics

- [`naturalSize`](naturalsize.md) — The natural dimensions of the media data that the track references.
