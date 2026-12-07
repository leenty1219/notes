---
title: "socketSecurityLevelKey"
path: /documentation/foundation/stream/propertykey/socketsecuritylevelkey
url: https://developer.apple.com/documentation/foundation/stream/propertykey/socketsecuritylevelkey
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# socketSecurityLevelKey

*Type Property*

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let socketSecurityLevelKey: Stream.PropertyKey
```

## Discussion

The security level of the target stream. See `Secure-Socket Layer (SSL) Security Level` for a list of possible values.

## See Also

### Type Properties

- [`dataWrittenToMemoryStreamKey`](datawrittentomemorystreamkey.md) — Value is an `NSData` instance containing the data written to a memory stream.
- [`fileCurrentOffsetKey`](filecurrentoffsetkey.md) — Value is an `NSNumber` object containing the current absolute offset of the stream.
- [`networkServiceType`](networkservicetype.md) — The type of service for the stream. Providing the service type allows the system to properly handle certain attributes of the stream, including routing and suspension behavior. Most streams do not need to set this property. See `Stream S...
- [`socksProxyConfigurationKey`](socksproxyconfigurationkey.md) — Value is an `NSDictionary` object containing SOCKS proxy configuration information.
