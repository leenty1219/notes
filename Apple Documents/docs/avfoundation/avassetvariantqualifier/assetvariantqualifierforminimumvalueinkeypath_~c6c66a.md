---
title: "assetVariantQualifierForMinimumValueInKeyPath:"
path: /documentation/avfoundation/avassetvariantqualifier/assetvariantqualifierforminimumvalueinkeypath:
url: https://developer.apple.com/documentation/avfoundation/avassetvariantqualifier/assetvariantqualifierforminimumvalueinkeypath:
kind: method
module: AVFoundation
---

# assetVariantQualifierForMinimumValueInKeyPath:

*Type Method*

Returns a qualifer for finding variant with minimum value in the input key path.

```occ
+ (instancetype) assetVariantQualifierForMinimumValueInKeyPath:(NSString *) keyPath;
```

## Parameters

- `keyPath`: AVAssetVariant keyPath. Allowed keyPath values are peakBitRate, averageBitRate, videoAttributes.presentationSize. Must be a valid, non-nil NSString.

## See Also

### Creating a variant qualifier

- [`init(variant:)`](init(variant_)~8eff19.md) — Creates a variant qualifier with an asset variant.
- [`AVAssetVariant`](../avassetvariant.md) — An object that represents a bit rate variant.
- [`init(predicate:)`](init(predicate_)~d18389.md) — Creates a variant qualifier with a predicate.
- [`assetVariantQualifierForMaximumValueInKeyPath:`](assetvariantqualifierformaximumvalueinkeypath_~866a2e.md) — Returns a qualifer for finding variant with maximum value in the input key path
