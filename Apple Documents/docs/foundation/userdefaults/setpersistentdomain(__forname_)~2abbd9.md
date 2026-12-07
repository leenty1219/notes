---
title: "setPersistentDomain(_:forName:)"
path: /documentation/foundation/userdefaults/setpersistentdomain(_:forname:)
url: https://developer.apple.com/documentation/foundation/userdefaults/setpersistentdomain(_:forname:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setPersistentDomain(_:forName:)

*Instance Method*

Replaces the keys and values in the specified domain with the new keys and values you supply.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func setPersistentDomain(_ domain: [String : Any], forName domainName: String)
```

## Parameters

- `domain`: A dictionary of keys and values to assign to the domain.
- `domainName`: The name of the domain to update. If you specify the identifier for the argument or registration domain, this method throws an exception.

## Discussion

This method removes the existing keys from the specified domain and then adds the new keys you provide. After updating the keys, this method generates a [`didChangeNotification`](didchangenotification.md) for registered observers.

## See Also

### Managing domain-specific values

- [`persistentDomain(forName:)`](persistentdomain(forname_)~ba4f05.md) — Retrieves the settings from the specified persistent domain.
- [`volatileDomain(forName:)`](volatiledomain(forname_)~cb5c5c.md) — Retrieves the settings from the specified volatile domain.
- [`setVolatileDomain(_:forName:)`](setvolatiledomain(__forname_)~4c7847.md) — Replaces the keys and values in the specified domain with the new keys and values you supply.
- [`removePersistentDomain(forName:)`](removepersistentdomain(forname_)~012b0e.md) — Removes the keys and values from the specified persistent domain.
- [`removeVolatileDomain(forName:)`](removevolatiledomain(forname_)~3d7be6.md) — Removes the keys and values from the specified volatile domain.
