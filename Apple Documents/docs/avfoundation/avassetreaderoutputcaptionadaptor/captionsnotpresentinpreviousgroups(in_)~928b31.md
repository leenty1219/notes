---
title: "captionsNotPresentInPreviousGroups(in:)"
path: /documentation/avfoundation/avassetreaderoutputcaptionadaptor/captionsnotpresentinpreviousgroups(in:)
url: https://developer.apple.com/documentation/avfoundation/avassetreaderoutputcaptionadaptor/captionsnotpresentinpreviousgroups(in:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+ (deprecated 27.0), iPadOS 18.0+ (deprecated 27.0), Mac Catalyst 15.0+ (deprecated 27.0), macOS 12.0+ (deprecated 27.0)"
---

# captionsNotPresentInPreviousGroups(in:)

*Instance Method*

Returns the set of captions in the caption group that weren’t vended by the adaptor.

**Availability:** iOS 18.0+ (deprecated 27.0), iPadOS 18.0+ (deprecated 27.0), Mac Catalyst 15.0+ (deprecated 27.0), macOS 12.0+ (deprecated 27.0)

```swift
func captionsNotPresentInPreviousGroups(in captionGroup: AVCaptionGroup) -> [AVCaption]
```

## Parameters

- `captionGroup`: The caption group to query.

## Return Value

An array of captions not previously vended by the adaptor, or an empty array if there are none.

## See Also

### Reading caption groups

- [`nextCaptionGroup()`](nextcaptiongroup().md) — Returns the next caption group. *(deprecated)*
