---
title: "withAudioUnit(_:)"
path: /documentation/avfaudio/avaudioionode/withaudiounit(_:)-57kv
url: https://developer.apple.com/documentation/avfaudio/avaudioionode/withaudiounit(_:)-57kv
kind: method
module: AVFAudio
platforms: "macOS 27.0+"
---

# withAudioUnit(_:)

*Instance Method*

Provides scoped access to the I/O node’s AudioUnit

**Availability:** macOS 27.0+

```swift
func withAudioUnit<R, E>(_ body: (borrowing AudioUnit?) throws(E) -> R) throws(E) -> R where E : Error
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

### Getting the Audio Unit

- [`withAudioUnit(_:)`](withaudiounit(__)-6i8ld~aeec2a.md) — Provides scoped access to the I/O node’s AudioUnit
- [`audioUnit`](audiounit-1bqu3.md) *(deprecated)*
- [`audioUnit`](audiounit-1caha.md) *(deprecated)*
