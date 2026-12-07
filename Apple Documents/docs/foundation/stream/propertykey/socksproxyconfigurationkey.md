---
title: "socksProxyConfigurationKey"
path: /documentation/foundation/stream/propertykey/socksproxyconfigurationkey
url: https://developer.apple.com/documentation/foundation/stream/propertykey/socksproxyconfigurationkey
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# socksProxyConfigurationKey

*Type Property*

Value is an `NSDictionary` object containing SOCKS proxy configuration information.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let socksProxyConfigurationKey: Stream.PropertyKey
```

## Discussion

The dictionary returned from the System Configuration framework for SOCKS proxies usually suffices.

## See Also

### Type Properties

- [`dataWrittenToMemoryStreamKey`](datawrittentomemorystreamkey.md) — Value is an `NSData` instance containing the data written to a memory stream.
- [`fileCurrentOffsetKey`](filecurrentoffsetkey.md) — Value is an `NSNumber` object containing the current absolute offset of the stream.
- [`networkServiceType`](networkservicetype.md) — The type of service for the stream. Providing the service type allows the system to properly handle certain attributes of the stream, including routing and suspension behavior. Most streams do not need to set this property. See `Stream S...
- [`socketSecurityLevelKey`](socketsecuritylevelkey.md)
