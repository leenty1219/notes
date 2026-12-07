---
title: "captionFormatConformerWithConversionSettings:"
path: /documentation/avfoundation/avcaptionformatconformer/captionformatconformerwithconversionsettings:
url: https://developer.apple.com/documentation/avfoundation/avcaptionformatconformer/captionformatconformerwithconversionsettings:
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# captionFormatConformerWithConversionSettings:

*Type Method*

A class method that creates a new object with format conversion settings.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```occ
+ (instancetype) captionFormatConformerWithConversionSettings:(NSDictionary<NSString *,id> *) conversionSettings;
```

## Parameters

- `conversionSettings`: A dictionary that specifies the conversion settings that this instance uses.

## Return Value

A new instance of [`AVCaptionFormatConformer`](../avcaptionformatconformer.md).

## See Also

### Creating a format conformer

- [`init(conversionSettings:)`](init(conversionsettings_)~7f5bf2.md) — Creates a new object with format conversion settings.
