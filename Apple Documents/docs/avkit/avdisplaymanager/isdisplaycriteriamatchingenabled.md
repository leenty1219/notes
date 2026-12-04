---
title: "isDisplayCriteriaMatchingEnabled"
path: /documentation/avkit/avdisplaymanager/isdisplaycriteriamatchingenabled
url: https://developer.apple.com/documentation/avkit/avdisplaymanager/isdisplaycriteriamatchingenabled
kind: property
module: AVKit
platforms: "tvOS 11.3+, visionOS 1.0+"
---

# isDisplayCriteriaMatchingEnabled

*Instance Property*

A Boolean value that indicates whether the user has enabled display critera matching.

**Availability:** tvOS 11.3+, visionOS 1.0+

```swift
var isDisplayCriteriaMatchingEnabled: Bool { get }
```

## Discussion

This value reflects the user’s current Match Content settings, which they set in the Settings app under Video and Audio > Match Content.

## See Also

### Matching a video’s native display mode

- [`preferredDisplayCriteria`](preferreddisplaycriteria.md) — A hint for the TV to set the display mode to best match the currently playing content’s display criteria.
- [`isDisplayModeSwitchInProgress`](isdisplaymodeswitchinprogress.md) — A Boolean value that indicates whether a display mode switch is in progress.
