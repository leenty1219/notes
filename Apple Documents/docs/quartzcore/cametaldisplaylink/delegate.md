---
title: "delegate"
path: /documentation/quartzcore/cametaldisplaylink/delegate
url: https://developer.apple.com/documentation/quartzcore/cametaldisplaylink/delegate
kind: property
module: Core Animation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# delegate

*Instance Property*

An instance of a type your app implements that responds to the system’s callbacks.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
weak var delegate: (any CAMetalDisplayLinkDelegate)? { get set }
```

## See Also

### Configuring a Display Link

- [`preferredFrameRateRange`](preferredframeraterange.md) — A range of frequencies your app allows for frame updates, affecting how often the system invokes your delegate’s callback.
- [`preferredFrameLatency`](preferredframelatency.md) — The amount of time, in frames, your app requests to render a frame.
