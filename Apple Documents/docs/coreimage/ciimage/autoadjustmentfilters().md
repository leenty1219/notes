---
title: "autoAdjustmentFilters()"
path: /documentation/coreimage/ciimage/autoadjustmentfilters()
url: https://developer.apple.com/documentation/coreimage/ciimage/autoadjustmentfilters()
kind: method
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS, visionOS 1.0+"
---

# autoAdjustmentFilters()

*Instance Method*

Returns all possible automatically selected and configured filters for adjusting the image.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS, visionOS 1.0+

```swift
func autoAdjustmentFilters() -> [CIFilter]
```

## Return Value

An array of [`CIFilter`](../cifilter-swift.class.md) instances preconfigured for correcting deficiencies in the supplied image.

## See Also

### Getting Autoadjustment Filters

- [`autoAdjustmentFilters(options:)`](autoadjustmentfilters(options_)~5080ce.md) — Returns a subset of automatically selected and configured filters for adjusting the image.
- [Autoadjustment Keys](../autoadjustment-keys.md) — Constants used as keys in the options dictionary for the [`autoAdjustmentFilters(options:)`](autoadjustmentfilters(options_)~5080ce.md) method.
