---
title: "currentItemIdentifier"
path: /documentation/avfoundation/avdelegatingplaybackcoordinator/currentitemidentifier
url: https://developer.apple.com/documentation/avfoundation/avdelegatingplaybackcoordinator/currentitemidentifier
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# currentItemIdentifier

*Instance Property*

An identifier of the current item.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
var currentItemIdentifier: String? { get }
```

## Discussion

The coordinator sets this value in a previous call to [`transitionToItem(withIdentifier:proposingInitialTimingBasedOn:)`](transitiontoitem(withidentifier_proposinginitialtimingbasedon_)~e945ca.md).
