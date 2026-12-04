---
title: "url"
path: /documentation/corenfc/nfcvascommandconfiguration/url
url: https://developer.apple.com/documentation/corenfc/nfcvascommandconfiguration/url
kind: property
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# url

*Instance Property*

A merchant URL.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
var url: URL? { get set }
```

## Discussion

The maximum length of the URL is 64 characters, including the schema. To disable the merchant URL, set [`url`](url.md) to `nil.`

## See Also

### Setting Configuration Items

- [`mode`](mode-swift.property.md) — A VAS protocol mode.
- [`VASMode`](../vasmode.md) — Constants that indicate the VAS protocol mode. *(deprecated)*
- [`passTypeIdentifier`](passtypeidentifier.md) — A type identifier for the Wallet Pass.
