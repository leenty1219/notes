---
title: "typedPayload(_:)"
path: /documentation/foundation/nsuseractivity/typedpayload(_:)
url: https://developer.apple.com/documentation/foundation/nsuseractivity/typedpayload(_:)
kind: method
module: Foundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# typedPayload(_:)

*Instance Method*

Decodes the user activity’s user info dictionary as an instance of the specified type.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
func typedPayload<T>(_ type: T.Type) throws -> T where T : Decodable, T : Encodable
```

## Parameters

- `type`: The type to decode from [`userInfo`](userinfo.md). The `type` must conform to [`Codable`](../../swift/codable.md).

## Return Value

The type-safe instance.

## Discussion

> **Important**
>
>  This method applies only to SwiftUI apps.

Use this method to retrieve information from the user activity’s [`userInfo`](userinfo.md) dictionary in a type-safe manner.

If the type can’t be decoded from the [`userInfo`](userinfo.md) dictionary, this method throws [`NSUserActivity.TypedPayloadError.invalidContent`](typedpayloaderror/invalidcontent.md).

## See Also

### Managing type-safe access to user info

- [`setTypedPayload(_:)`](settypedpayload(__)~e7d9f3.md) — Encodes the specified payload into the user activity’s user info dictionary.
- [`NSUserActivity.TypedPayloadError`](typedpayloaderror.md) — An enumeration that describes the error types for getting and setting a typed payload.
