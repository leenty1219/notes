---
title: "components(matching:)"
path: /documentation/avfaudio/avaudiounitcomponentmanager/components(matching:)-96l2c
url: https://developer.apple.com/documentation/avfaudio/avaudiounitcomponentmanager/components(matching:)-96l2c
kind: method
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# components(matching:)

*Instance Method*

Gets an array of audio component objects that match the search predicate.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
func components(matching predicate: NSPredicate) -> [AVAudioUnitComponent]
```

## Parameters

- `predicate`: The search predicate.

## Return Value

An array of `AVAudioComponent` objects that match the predicate.

## Discussion

You use the audio component’s information or tags to build search criteria, such as `“typeName CONTAINS 'Effect'"` or `“tags IN {'Sampler', 'MIDI'}"`.

## See Also

### Getting matching audio components

- [`components(matching:)`](components(matching_)-9qt94~b95991.md) — Gets an array of audio component objects that match the description.
- [`components(passingTest:)`](components(passingtest_)~3232ad.md) — Gets an array of audio components that pass the block method.
