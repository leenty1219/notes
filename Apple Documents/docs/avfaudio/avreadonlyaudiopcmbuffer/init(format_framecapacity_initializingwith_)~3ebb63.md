---
title: "init(format:frameCapacity:initializingWith:)"
path: /documentation/avfaudio/avreadonlyaudiopcmbuffer/init(format:framecapacity:initializingwith:)
url: https://developer.apple.com/documentation/avfaudio/avreadonlyaudiopcmbuffer/init(format:framecapacity:initializingwith:)
kind: init
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# init(format:frameCapacity:initializingWith:)

*Initializer*

Creates a read-only buffer by allocating and initializing audio data via closure.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
init(format: AVAudioFormat, frameCapacity: Int, initializingWith: (UnsafeMutablePointer<AudioBufferList>) throws -> Void) throws
```

## Parameters

- `format`: The audio format for the buffer.
- `frameCapacity`: The capacity in audio frames.
- `initializingWith`: Closure that receives the mutable AudioBufferList to initialize.

## Discussion

> **Throws**
>
> An error if allocation fails or the closure throws.

## See Also

### Creating a read-only buffer

- [`init(copying:)`](init(copying_)~6607d7.md) — Creates a read-only buffer by copying audio data from an existing PCM buffer.
- [`init(unsafeRetaining:)`](init(unsaferetaining_)~9cd1da.md) — Creates a read-only buffer by retaining the existing PCM buffer without copying.
