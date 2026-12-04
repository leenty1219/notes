---
title: "persistentDomain(forName:)"
path: /documentation/foundation/userdefaults/persistentdomain(forname:)
url: https://developer.apple.com/documentation/foundation/userdefaults/persistentdomain(forname:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# persistentDomain(forName:)

*Instance Method*

Retrieves the settings from the specified persistent domain.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func persistentDomain(forName domainName: String) -> [String : Any]?
```

## Parameters

- `domainName`: The name of the persistent domain. Specify your app’s bundle identifier to retrieve any app-specific keys. Specify the [`globalDomain`](globaldomain.md) identifier to retrieve keys in the global domain.

## Return Value

A dictionary containing the keys and values from the specified domain. If the domain doesn’t contain any keys, or is a volatile domain, the method returns `nil`.

## Discussion

This method retrieves only the keys and values from the specified domain. It doesn’t retrieve keys from other persistent or volatile domains.

## See Also

### Managing domain-specific values

- [`setPersistentDomain(_:forName:)`](setpersistentdomain(__forname_)~2abbd9.md) — Replaces the keys and values in the specified domain with the new keys and values you supply.
- [`volatileDomain(forName:)`](volatiledomain(forname_)~cb5c5c.md) — Retrieves the settings from the specified volatile domain.
- [`setVolatileDomain(_:forName:)`](setvolatiledomain(__forname_)~4c7847.md) — Replaces the keys and values in the specified domain with the new keys and values you supply.
- [`removePersistentDomain(forName:)`](removepersistentdomain(forname_)~012b0e.md) — Removes the keys and values from the specified persistent domain.
- [`removeVolatileDomain(forName:)`](removevolatiledomain(forname_)~3d7be6.md) — Removes the keys and values from the specified volatile domain.
