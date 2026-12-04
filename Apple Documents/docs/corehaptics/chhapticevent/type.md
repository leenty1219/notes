---
title: "type"
path: /documentation/corehaptics/chhapticevent/type
url: https://developer.apple.com/documentation/corehaptics/chhapticevent/type
kind: property
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# type

*Instance Property*

The type of the haptic event.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
var type: CHHapticEvent.EventType { get }
```

## Discussion

An audio event can be one of two types: [`audioCustom`](eventtype/audiocustom.md) or [`audioContinuous`](eventtype/audiocontinuous.md). Haptic events can be [`hapticTransient`](eventtype/haptictransient.md) or [`hapticContinuous`](eventtype/hapticcontinuous.md):

![A chart comparing a transient haptic pattern on the left with a continuous haptic pattern on the right. Transient patterns are instantaneous impulses with almost zero duration, while continuous patterns have a nonzero duration.](https://developer.apple.com/images/com.apple.corehaptics/media-3197270@2x.png)

A transient event lasts a split-second and registers as a tap or impulse, whereas a continuous event feels like an extended buzz of longer duration.

## See Also

### Categorizing Haptic Events

- [`CHHapticEvent.EventType`](eventtype.md) — The types of audio and haptic event waveforms.
