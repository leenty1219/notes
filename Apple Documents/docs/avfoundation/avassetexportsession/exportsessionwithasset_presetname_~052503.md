---
title: "exportSessionWithAsset:presetName:"
path: /documentation/avfoundation/avassetexportsession/exportsessionwithasset:presetname:
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/exportsessionwithasset:presetname:
kind: method
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# exportSessionWithAsset:presetName:

*Type Method*

Returns a new asset export session that uses the specified preset.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```occ
+ (instancetype) exportSessionWithAsset:(AVAsset *) asset presetName:(NSString *) presetName;
```

## Parameters

- `asset`: The asset to export.
- `presetName`: A string constant that specifies the preset template for the export. See [Export presets](../export-presets.md) for values an asset export session supports.

## Return Value

An asset export session.

## See Also

### Creating an export session

- [`init(asset:presetName:)`](init(asset_presetname_)~dfdfa2.md) — Creates an export session with a preset configuration.
- [Export presets](../export-presets.md) — Configure an export session to output media in standard sizes and formats.
