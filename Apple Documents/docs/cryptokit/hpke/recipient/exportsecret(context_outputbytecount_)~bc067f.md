---
title: "exportSecret(context:outputByteCount:)"
path: /documentation/cryptokit/hpke/recipient/exportsecret(context:outputbytecount:)
url: https://developer.apple.com/documentation/cryptokit/hpke/recipient/exportsecret(context:outputbytecount:)
kind: method
module: Apple CryptoKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# exportSecret(context:outputByteCount:)

*Instance Method*

Exports a secret given domain-separation context and the desired output length.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
func exportSecret<Context>(context: Context, outputByteCount: Int) throws -> SymmetricKey where Context : DataProtocol
```

## Parameters

- `context`: Application-specific information providing context on the use of this key.
- `outputByteCount`: The desired length of the exported secret.

## Return Value

The exported secret.
