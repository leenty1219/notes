---
title: "decodeXPCObject(ofType:forKey:)"
path: /documentation/foundation/nsxpccoder/decodexpcobject(oftype:forkey:)
url: https://developer.apple.com/documentation/foundation/nsxpccoder/decodexpcobject(oftype:forkey:)
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# decodeXPCObject(ofType:forKey:)

*Instance Method*

Decodes an object and validates that its type matches the type a service provides over XPC.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func decodeXPCObject(ofType type: xpc_type_t, forKey key: String) -> xpc_object_t?
```

## Parameters

- `type`: An opaque pointer to an encoded XPC object.
- `key`: A string that your app uses to reference the decoded object.

## Return Value

An object that XPC can encode.

## Discussion

The [`decodeXPCObject(ofType:forKey:)`](decodexpcobject(oftype_forkey_)~840188.md) method validates that the type of the decoded object matches the type of the encoded object. If they don’t match, the [`NSXPCCoder`](../nsxpccoder.md) throws an exception in support of [`NSSecureCoding`](../nssecurecoding.md).

Be sure to check the result against [`null`](../nsnull/null.md) if you call an [`XPC`](../../xpc.md) function because calling an [`XPC`](../../xpc.md) function on a [`null`](../nsnull/null.md) object results in a crash.

## See Also

### Encoding and Decoding

- [`encodeXPCObject(_:forKey:)`](encodexpcobject(__forkey_)~7d95ac.md) — Encodes an object to send over an XPC connection.
