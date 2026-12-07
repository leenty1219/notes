---
title: "components(passingTest:)"
path: /documentation/avfaudio/avaudiounitcomponentmanager/components(passingtest:)
url: https://developer.apple.com/documentation/avfaudio/avaudiounitcomponentmanager/components(passingtest:)
kind: method
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# components(passingTest:)

*Instance Method*

Gets an array of audio components that pass the block method.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
func components(passingTest testHandler: @escaping (AVAudioUnitComponent, UnsafeMutablePointer<ObjCBool>) -> Bool) -> [AVAudioUnitComponent]
```

## Parameters

- `testHandler`: The block to apply to the audio unit components.

  The block takes two parameters.

  - **comp**: A block to test.
- **stop**: A reference to a Boolean value. To stop further processing of the search, the block sets the value to [`true`](../../swift/true.md). The stop argument is an out-only argument. Only set this Boolean to [`true`](../../swift/true.md) within the block.

  The block returns a Boolean value that indicates whether `comp` passes the test. Returning [`true`](../../swift/true.md) stops further processing of the audio components.

## Return Value

An array of audio components that pass the test.

## Discussion

For each audio component the manager finds, the system calls the block method. If the block returns [`true`](../../swift/true.md), the method adds `AVAudioComponent` instance to the array.

## See Also

### Getting matching audio components

- [`components(matching:)`](components(matching_)-9qt94~b95991.md) — Gets an array of audio component objects that match the description.
- [`components(matching:)`](components(matching_)-96l2c~959f1f.md) — Gets an array of audio component objects that match the search predicate.
