---
title: "passTypeIdentifier"
path: /documentation/corenfc/nfcvascommandconfiguration/passtypeidentifier
url: https://developer.apple.com/documentation/corenfc/nfcvascommandconfiguration/passtypeidentifier
kind: property
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# passTypeIdentifier

*Instance Property*

A type identifier for the Wallet Pass.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
var passTypeIdentifier: String { get set }
```

## Discussion

The reader session uses the string value to calculate the merchant ID value for the `GET VAS DATA` command.

## See Also

### Setting Configuration Items

- [`mode`](mode-swift.property.md) — A VAS protocol mode.
- [`VASMode`](../vasmode.md) — Constants that indicate the VAS protocol mode. *(deprecated)*
- [`url`](url.md) — A merchant URL.
