---
title: "init(base64Encoded:options:)"
path: /documentation/foundation/nsdata/init(base64encoded:options:)-3ksry
url: https://developer.apple.com/documentation/foundation/nsdata/init(base64encoded:options:)-3ksry
kind: init
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(base64Encoded:options:)

*Initializer*

Initializes a data object with the given Base64 encoded string.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?(base64Encoded base64String: String, options: NSData.Base64DecodingOptions = [])
```

## Parameters

- `base64String`: A Base-64 encoded string.
- `options`: A mask that specifies options for Base-64 decoding the data. Possible values are given in [`NSData.Base64DecodingOptions`](base64decodingoptions.md).

## Return Value

A data object built by Base64 decoding the provided string. Returns `nil` if the data object could not be decoded.

## Discussion

The default implementation of this method will reject non-alphabet characters, including line break characters. To support different encodings and ignore non-alphabet characters, specify an `options` value of [`ignoreUnknownCharacters`](base64decodingoptions/ignoreunknowncharacters.md).
