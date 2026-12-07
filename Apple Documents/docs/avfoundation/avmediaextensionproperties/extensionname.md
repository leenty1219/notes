---
title: "extensionName"
path: /documentation/avfoundation/avmediaextensionproperties/extensionname
url: https://developer.apple.com/documentation/avfoundation/avmediaextensionproperties/extensionname
kind: property
module: AVFoundation
platforms: "macOS 15.0+"
---

# extensionName

*Instance Property*

The name of the Media Extension.

**Availability:** macOS 15.0+

```swift
var extensionName: String { get }
```

## Discussion

This value corresponds to the extension’s [`CFBundleDisplayName`](../../bundleresources/information-property-list/cfbundledisplayname.md).

## See Also

### Inspecting the extension

- [`containingBundleName`](containingbundlename.md) — The name of the containing app bundle.
- [`extensionIdentifier`](extensionidentifier.md)
- [`extensionURL`](extensionurl.md) — The file URL of the Media Extension bundle.
- [`containingBundleURL`](containingbundleurl.md) — The file URL of the host application for the Media Extension.
