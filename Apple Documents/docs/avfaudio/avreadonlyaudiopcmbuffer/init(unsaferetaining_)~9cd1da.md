---
title: "init(unsafeRetaining:)"
path: /documentation/avfaudio/avreadonlyaudiopcmbuffer/init(unsaferetaining:)
url: https://developer.apple.com/documentation/avfaudio/avreadonlyaudiopcmbuffer/init(unsaferetaining:)
kind: init
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# init(unsafeRetaining:)

*Initializer*

Creates a read-only buffer by retaining the existing PCM buffer without copying.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
init(unsafeRetaining buffer: sending AVAudioPCMBuffer)
```

## Parameters

- `buffer`: The PCM buffer to retain (not copied).

## Discussion

> **Warning**
>
> The caller must ensure the original buffer is not modified while this read-only buffer is in use. Violating this contract results in undefined behavior.

## See Also

### Creating a read-only buffer

- [`init(copying:)`](init(copying_)~6607d7.md) — Creates a read-only buffer by copying audio data from an existing PCM buffer.
- [`init(format:frameCapacity:initializingWith:)`](init(format_framecapacity_initializingwith_)~3ebb63.md) — Creates a read-only buffer by allocating and initializing audio data via closure.
