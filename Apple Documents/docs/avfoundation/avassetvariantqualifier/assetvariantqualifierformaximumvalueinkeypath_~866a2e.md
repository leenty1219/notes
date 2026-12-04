---
title: "assetVariantQualifierForMaximumValueInKeyPath:"
path: /documentation/avfoundation/avassetvariantqualifier/assetvariantqualifierformaximumvalueinkeypath:
url: https://developer.apple.com/documentation/avfoundation/avassetvariantqualifier/assetvariantqualifierformaximumvalueinkeypath:
kind: method
module: AVFoundation
---

# assetVariantQualifierForMaximumValueInKeyPath:

*Type Method*

Returns a qualifer for finding variant with maximum value in the input key path

```occ
+ (instancetype) assetVariantQualifierForMaximumValueInKeyPath:(NSString *) keyPath;
```

## Parameters

- `keyPath`: AVAssetVariant keyPath. Allowed keyPath values are peakBitRate, averageBitRate, videoAttributes.presentationSize. Must be a valid, non-nil NSString.

## See Also

### Creating a variant qualifier

- [`init(variant:)`](init(variant_)~8eff19.md) — Creates a variant qualifier with an asset variant.
- [`AVAssetVariant`](../avassetvariant.md) — An object that represents a bit rate variant.
- [`init(predicate:)`](init(predicate_)~d18389.md) — Creates a variant qualifier with a predicate.
- [`assetVariantQualifierForMinimumValueInKeyPath:`](assetvariantqualifierforminimumvalueinkeypath_~c6c66a.md) — Returns a qualifer for finding variant with minimum value in the input key path.
