---
title: "selectedMediaOption(in:)"
path: /documentation/avfoundation/avplayeritem/selectedmediaoption(in:)
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/selectedmediaoption(in:)
kind: method
module: AVFoundation
platforms: "iOS 5.0+ (deprecated 11.0), iPadOS 5.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.8+ (deprecated 10.13), tvOS 9.0+ (deprecated 11.0)"
---

# selectedMediaOption(in:)

*Instance Method*

Returns the media selection option that’s currently selected from the specified group.

**Availability:** iOS 5.0+ (deprecated 11.0), iPadOS 5.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.8+ (deprecated 10.13), tvOS 9.0+ (deprecated 11.0)

```swift
func selectedMediaOption(in mediaSelectionGroup: AVMediaSelectionGroup) -> AVMediaSelectionOption?
```

## Parameters

- `mediaSelectionGroup`: A media selection group obtained from the player item’s asset.

## Return Value

An instance of [`AVMediaSelectionOption`](../avmediaselectionoption.md) that describes the currently selected option in the group.

## Discussion

If the value of the [`allowsEmptySelection`](../avmediaselectiongroup/allowsemptyselection.md) property of `mediaSelectionGroup` is [`true`](../../swift/true.md), the currently selected option in the group may be `nil`.
