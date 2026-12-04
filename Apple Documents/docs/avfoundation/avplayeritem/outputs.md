---
title: "outputs"
path: /documentation/avfoundation/avplayeritem/outputs
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/outputs
kind: property
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# outputs

*Instance Property*

An array of outputs associated with the player item.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
nonisolated var outputs: [AVPlayerItemOutput] { get }
```

## Discussion

This property contains the collection of [`AVPlayerItemOutput`](../avplayeritemoutput.md) objects used to transfer media data to the player object.

## See Also

### Managing player item outputs

- [`add(_:)`](add(__)-16ctk~16c56e.md) — Adds the specified player item output object to the receiver.
- [`remove(_:)`](remove(__)-46b1r~ff9996.md) — Removes the specified player item output object from the receiver.
