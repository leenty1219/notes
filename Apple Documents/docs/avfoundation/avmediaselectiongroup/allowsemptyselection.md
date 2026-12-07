---
title: "allowsEmptySelection"
path: /documentation/avfoundation/avmediaselectiongroup/allowsemptyselection
url: https://developer.apple.com/documentation/avfoundation/avmediaselectiongroup/allowsemptyselection
kind: property
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# allowsEmptySelection

*Instance Property*

A Boolean value that indicates whether it’s possible to present none of the options in the group when an associated player item is played.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var allowsEmptySelection: Bool { get }
```

## Discussion

If the value of this property is [`true`](../../swift/true.md), you can deselect all of the available media options in the group by passing `nil` as the specified [`AVMediaSelectionOption`](../avmediaselectionoption.md) object to [`select(_:in:)`](../avplayeritem/select(__in_)~66206a.md).
