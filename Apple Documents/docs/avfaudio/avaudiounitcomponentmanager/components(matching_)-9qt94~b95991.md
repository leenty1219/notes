---
title: "components(matching:)"
path: /documentation/avfaudio/avaudiounitcomponentmanager/components(matching:)-9qt94
url: https://developer.apple.com/documentation/avfaudio/avaudiounitcomponentmanager/components(matching:)-9qt94
kind: method
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# components(matching:)

*Instance Method*

Gets an array of audio component objects that match the description.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
func components(matching desc: AudioComponentDescription) -> [AVAudioUnitComponent]
```

## Return Value

An array of `AVAudioComponent` objects that match the `description`.

## Discussion

- desc: The [`AudioComponentDescription`](../../audiotoolbox/audiocomponentdescription.md) structure to match. The method uses the `type`, `subtype` and `manufacturer` fields to search for matching audio units. A value of `0` for any of these fields is a wildcard and returns the first match the method finds.

## See Also

### Getting matching audio components

- [`components(matching:)`](components(matching_)-96l2c~959f1f.md) — Gets an array of audio component objects that match the search predicate.
- [`components(passingTest:)`](components(passingtest_)~3232ad.md) — Gets an array of audio components that pass the block method.
