---
title: "withAudioUnit(_:)"
path: /documentation/avfaudio/avaudiounit/withaudiounit(_:)-66uo7
url: https://developer.apple.com/documentation/avfaudio/avaudiounit/withaudiounit(_:)-66uo7
kind: method
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# withAudioUnit(_:)

*Instance Method*

Provides scoped access to the audio unit’s AudioUnit

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
func withAudioUnit<R, E>(_ body: (borrowing AudioUnit) throws(E) -> R) throws(E) -> R where E : Error
```

## Parameters

- `body`: A closure that receives the AudioUnit instance

## Return Value

The value returned by the closure

## Discussion

This method provides thread-safe, scoped access to the underlying AudioUnit. The audio unit reference is only valid within the closure and must not be retained or accessed outside of it.

> **Throws**
>
> Rethrows any error thrown by the closure

## See Also

### Accessing the underlying Audio Unit

- [`withAudioUnit(_:)`](withaudiounit(__)-6c2ze~76a18a.md) — Provides scoped access to the audio unit’s AudioUnit
- [`audioUnit`](audiounit-5vuo0.md) *(deprecated)*
- [`audioUnit`](audiounit-7dsac.md) *(deprecated)*
