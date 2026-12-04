---
title: "entersReaderIfAvailable"
path: /documentation/safariservices/sfsafariviewcontroller/configuration-swift.class/entersreaderifavailable
url: https://developer.apple.com/documentation/safariservices/sfsafariviewcontroller/configuration-swift.class/entersreaderifavailable
kind: property
module: Safari Services
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# entersReaderIfAvailable

*Instance Property*

A value that specifies whether Safari should enter Reader mode, if it is available.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
var entersReaderIfAvailable: Bool { get set }
```

## Discussion

Set the value to [`true`](../../../swift/true.md) if Reader mode should be entered automatically when it is available for the webpage; otherwise, [`false`](../../../swift/false.md). The default value is [`false`](../../../swift/false.md). Set this configuration property instead of initializing a view controller with [`init(url:entersReaderIfAvailable:)`](../init(url_entersreaderifavailable_)-3aatz~7179b5.md).

## See Also

### Configuring a Safari View Controller

- [`barCollapsingEnabled`](barcollapsingenabled.md)
- [`eventAttribution`](eventattribution.md) — An object you use to send tap event attribution data to the browser for Private Click Measurement.
