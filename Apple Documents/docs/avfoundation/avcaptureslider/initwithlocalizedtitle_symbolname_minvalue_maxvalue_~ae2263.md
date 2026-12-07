---
title: "initWithLocalizedTitle:symbolName:minValue:maxValue:"
path: /documentation/avfoundation/avcaptureslider/initwithlocalizedtitle:symbolname:minvalue:maxvalue:
url: https://developer.apple.com/documentation/avfoundation/avcaptureslider/initwithlocalizedtitle:symbolname:minvalue:maxvalue:
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# initWithLocalizedTitle:symbolName:minValue:maxValue:

*Instance Method*

Creates a continuous slider control that selects a value from a bounded range.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```occ
- (instancetype) initWithLocalizedTitle:(NSString *) localizedTitle symbolName:(NSString *) symbolName minValue:(float) minValue maxValue:(float) maxValue;
```

## Parameters

- `localizedTitle`: A localized title that describes the slider’s action.
- `symbolName`: A symbol name from the SF Symbols library.
- `minValue`: The lower bound of the range.
- `maxValue`: The upper bound of the range.

## Discussion

Use continuous sliders when your use case supports selecting any value in the specified range.

## See Also

### Creating a slider

- [`initWithLocalizedTitle:symbolName:minValue:maxValue:step:`](initwithlocalizedtitle_symbolname_minvalue_maxvalue_step_~2f6fc5.md) — Creates a discrete slider control that selects a stepped value from a bounded range.
- [`initWithLocalizedTitle:symbolName:values:`](initwithlocalizedtitle_symbolname_values_~32c267.md) — Creates a discrete slider control that selects a value from a list.
