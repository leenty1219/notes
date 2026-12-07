---
title: "eventAttribution"
path: /documentation/safariservices/sfsafariviewcontroller/configuration-swift.class/eventattribution
url: https://developer.apple.com/documentation/safariservices/sfsafariviewcontroller/configuration-swift.class/eventattribution
kind: property
module: Safari Services
platforms: "iOS 15.2+, iPadOS 15.2+, Mac Catalyst 15.2+, visionOS 1.0+"
---

# eventAttribution

*Instance Property*

An object you use to send tap event attribution data to the browser for Private Click Measurement.

**Availability:** iOS 15.2+, iPadOS 15.2+, Mac Catalyst 15.2+, visionOS 1.0+

```swift
@NSCopying var eventAttribution: UIEventAttribution? { get set }
```

## Discussion

For more information about preparing event attribution data, see [`UIEventAttribution`](../../../uikit/uieventattribution.md).

## See Also

### Configuring a Safari View Controller

- [`entersReaderIfAvailable`](entersreaderifavailable.md) — A value that specifies whether Safari should enter Reader mode, if it is available.
- [`barCollapsingEnabled`](barcollapsingenabled.md)
