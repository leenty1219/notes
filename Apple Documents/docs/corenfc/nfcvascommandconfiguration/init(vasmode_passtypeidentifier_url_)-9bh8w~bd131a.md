---
title: "init(vasMode:passTypeIdentifier:url:)"
path: /documentation/corenfc/nfcvascommandconfiguration/init(vasmode:passtypeidentifier:url:)-9bh8w
url: https://developer.apple.com/documentation/corenfc/nfcvascommandconfiguration/init(vasmode:passtypeidentifier:url:)-9bh8w
kind: init
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# init(vasMode:passTypeIdentifier:url:)

*Initializer*

Creates a VAS command configuration object.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
init(vasMode mode: NFCVASCommandConfiguration.Mode, passTypeIdentifier: String, url: URL?)
```

## Parameters

- `mode`: A VAS operation mode.
- `passTypeIdentifier`: A type identifier for the Wallet pass.
- `url`: A URL when `mode` is `VASModeURLOnly`; otherwise set to `nil`. The maximum length of the URL is 64 characters, including the schema.

## Return Value

A newly initialized VAS command configuration object.
