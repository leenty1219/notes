---
title: "beginConfiguration()"
path: /documentation/avfoundation/avcapturesession/beginconfiguration()
url: https://developer.apple.com/documentation/avfoundation/avcapturesession/beginconfiguration()
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+"
---

# beginConfiguration()

*Instance Method*

Marks the beginning of changes to a running capture session’s configuration to perform in a single atomic update.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+

```swift
func beginConfiguration()
```

## Mentioned in

- [Setting up a capture session](../setting-up-a-capture-session.md)

## Discussion

Call this method and [`commitConfiguration()`](commitconfiguration().md) to batch multiple configuration operations on a running session into an atomic update.

After you call this method, you can add or remove outputs, alter the [`sessionPreset`](sessionpreset.md), or configure individual capture input or output properties. The session configuration doesn’t change until you invoke [`commitConfiguration()`](commitconfiguration().md), at which the system updates all settings. You can nest [`beginConfiguration()`](beginconfiguration().md) and [`commitConfiguration()`](commitconfiguration().md) pairs, and the system applies the changes when you call the outermost commit.

## See Also

### Configuring a session

- [`commitConfiguration()`](commitconfiguration().md) — Commits one or more changes to a running capture session’s configuration in a single atomic update.
