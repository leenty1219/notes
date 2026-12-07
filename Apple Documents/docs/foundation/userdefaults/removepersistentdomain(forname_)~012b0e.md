---
title: "removePersistentDomain(forName:)"
path: /documentation/foundation/userdefaults/removepersistentdomain(forname:)
url: https://developer.apple.com/documentation/foundation/userdefaults/removepersistentdomain(forname:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removePersistentDomain(forName:)

*Instance Method*

Removes the keys and values from the specified persistent domain.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func removePersistentDomain(forName domainName: String)
```

## Parameters

- `domainName`: The name of the domain to clear. If you specify the identifier for the argument or registration domain, this method throws an exception.

## Discussion

This method removes all of the keys and values from the specified domain. After clearing the domain’s contents, this method generates a [`didChangeNotification`](didchangenotification.md) for registered observers.

## See Also

### Managing domain-specific values

- [`persistentDomain(forName:)`](persistentdomain(forname_)~ba4f05.md) — Retrieves the settings from the specified persistent domain.
- [`setPersistentDomain(_:forName:)`](setpersistentdomain(__forname_)~2abbd9.md) — Replaces the keys and values in the specified domain with the new keys and values you supply.
- [`volatileDomain(forName:)`](volatiledomain(forname_)~cb5c5c.md) — Retrieves the settings from the specified volatile domain.
- [`setVolatileDomain(_:forName:)`](setvolatiledomain(__forname_)~4c7847.md) — Replaces the keys and values in the specified domain with the new keys and values you supply.
- [`removeVolatileDomain(forName:)`](removevolatiledomain(forname_)~3d7be6.md) — Removes the keys and values from the specified volatile domain.
