---
title: "nextCaptionGroup()"
path: /documentation/avfoundation/avassetreaderoutputcaptionadaptor/nextcaptiongroup()
url: https://developer.apple.com/documentation/avfoundation/avassetreaderoutputcaptionadaptor/nextcaptiongroup()
kind: method
module: AVFoundation
platforms: "iOS 18.0+ (deprecated 27.0), iPadOS 18.0+ (deprecated 27.0), Mac Catalyst 15.0+ (deprecated 27.0), macOS 12.0+ (deprecated 27.0)"
---

# nextCaptionGroup()

*Instance Method*

Returns the next caption group.

**Availability:** iOS 18.0+ (deprecated 27.0), iPadOS 18.0+ (deprecated 27.0), Mac Catalyst 15.0+ (deprecated 27.0), macOS 12.0+ (deprecated 27.0)

```swift
func nextCaptionGroup() -> AVCaptionGroup?
```

## Return Value

The caption group, or `nil` of there are no more groups.

## See Also

### Reading caption groups

- [`captionsNotPresentInPreviousGroups(in:)`](captionsnotpresentinpreviousgroups(in_)~928b31.md) — Returns the set of captions in the caption group that weren’t vended by the adaptor. *(deprecated)*
