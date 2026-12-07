---
title: "networkServiceType"
path: /documentation/foundation/stream/propertykey/networkservicetype
url: https://developer.apple.com/documentation/foundation/stream/propertykey/networkservicetype
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# networkServiceType

*Type Property*

The type of service for the stream. Providing the service type allows the system to properly handle certain attributes of the stream, including routing and suspension behavior. Most streams do not need to set this property. See `Stream Service Types` for a list of possible values.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let networkServiceType: Stream.PropertyKey
```

## See Also

### Type Properties

- [`dataWrittenToMemoryStreamKey`](datawrittentomemorystreamkey.md) — Value is an `NSData` instance containing the data written to a memory stream.
- [`fileCurrentOffsetKey`](filecurrentoffsetkey.md) — Value is an `NSNumber` object containing the current absolute offset of the stream.
- [`socketSecurityLevelKey`](socketsecuritylevelkey.md)
- [`socksProxyConfigurationKey`](socksproxyconfigurationkey.md) — Value is an `NSDictionary` object containing SOCKS proxy configuration information.
