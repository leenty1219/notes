---
title: "AVSampleBufferVideoRenderer.PresentationTimeExpectation"
path: /documentation/avfoundation/avsamplebuffervideorenderer/presentationtimeexpectation-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avsamplebuffervideorenderer/presentationtimeexpectation-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+"
---

# AVSampleBufferVideoRenderer.PresentationTimeExpectation

*Enumeration*

Options that specify the expected presentation time stamps of enqueue samples.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+

```swift
enum PresentationTimeExpectation
```

## Topics

### Expectations

- [`AVSampleBufferVideoRenderer.PresentationTimeExpectation.minimumUpcoming(_:)`](presentationtimeexpectation-swift.enum/minimumupcoming(__)~4ec0aa.md)
- [`AVSampleBufferVideoRenderer.PresentationTimeExpectation.monotonicallyIncreasing`](presentationtimeexpectation-swift.enum/monotonicallyincreasing.md)
- [`AVSampleBufferVideoRenderer.PresentationTimeExpectation.none`](presentationtimeexpectation-swift.enum/none.md)

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Setting presentation time expectations

- [`presentationTimeExpectation`](presentationtimeexpectation-swift.property.md)
