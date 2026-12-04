---
title: "options"
path: /documentation/avfoundation/avmediaselectiongroup/options
url: https://developer.apple.com/documentation/avfoundation/avmediaselectiongroup/options
kind: property
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# options

*Instance Property*

A collection of mutually exclusive media selection options

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var options: [AVMediaSelectionOption] { get }
```

## Discussion

The value of the property is an array of [`AVMediaSelectionOption`](../avmediaselectionoption.md) objects.

## See Also

### Accessing media selection options

- [`mediaSelectionOption(withPropertyList:)`](mediaselectionoption(withpropertylist_)~dc5d5c.md) — Returns the media selection options that match the given property list.
- [`defaultOption`](defaultoption.md) — The default option in the group.
