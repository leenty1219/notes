---
title: "initWithLocalizedTitle:symbolName:minValue:maxValue:step:"
path: /documentation/avfoundation/avcaptureslider/initwithlocalizedtitle:symbolname:minvalue:maxvalue:step:
url: https://developer.apple.com/documentation/avfoundation/avcaptureslider/initwithlocalizedtitle:symbolname:minvalue:maxvalue:step:
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# initWithLocalizedTitle:symbolName:minValue:maxValue:step:

*Instance Method*

Creates a discrete slider control that selects a stepped value from a bounded range.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```occ
- (instancetype) initWithLocalizedTitle:(NSString *) localizedTitle symbolName:(NSString *) symbolName minValue:(float) minValue maxValue:(float) maxValue step:(float) step;
```

## Parameters

- `localizedTitle`: A localized title that describes the slider’s action.
- `symbolName`: A symbol name from the SF Symbols library.
- `minValue`: The lower bound of the range.
- `maxValue`: The upper bound of the range.
- `step`: The distance between each valid value. This specified value must be greater than `0` or the system throws an [`invalidArgumentException`](../../foundation/nsexceptionname/invalidargumentexception.md).

## Discussion

Use discrete sliders when your use case supports selecting stepped values within the specified range.

## See Also

### Creating a slider

- [`initWithLocalizedTitle:symbolName:minValue:maxValue:`](initwithlocalizedtitle_symbolname_minvalue_maxvalue_~ae2263.md) — Creates a continuous slider control that selects a value from a bounded range.
- [`initWithLocalizedTitle:symbolName:values:`](initwithlocalizedtitle_symbolname_values_~32c267.md) — Creates a discrete slider control that selects a value from a list.
