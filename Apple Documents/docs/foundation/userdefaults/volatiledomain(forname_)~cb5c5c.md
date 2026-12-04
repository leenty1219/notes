---
title: "volatileDomain(forName:)"
path: /documentation/foundation/userdefaults/volatiledomain(forname:)
url: https://developer.apple.com/documentation/foundation/userdefaults/volatiledomain(forname:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# volatileDomain(forName:)

*Instance Method*

Retrieves the settings from the specified volatile domain.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func volatileDomain(forName domainName: String) -> [String : Any]
```

## Parameters

- `domainName`: The name of the volatile domain. For example, specify the [`argumentDomain`](argumentdomain.md) identifier to retrieve the command-line settings.

## Return Value

A dictionary containing the keys and values from the specified domain. If the domain doesn’t contain any keys, or is a persistent domain, this method returns `nil`.

## Discussion

This method retrieves only the keys and values from the specified domain. It doesn’t retrieve keys from other persistent or volatile domains.

## See Also

### Managing domain-specific values

- [`persistentDomain(forName:)`](persistentdomain(forname_)~ba4f05.md) — Retrieves the settings from the specified persistent domain.
- [`setPersistentDomain(_:forName:)`](setpersistentdomain(__forname_)~2abbd9.md) — Replaces the keys and values in the specified domain with the new keys and values you supply.
- [`setVolatileDomain(_:forName:)`](setvolatiledomain(__forname_)~4c7847.md) — Replaces the keys and values in the specified domain with the new keys and values you supply.
- [`removePersistentDomain(forName:)`](removepersistentdomain(forname_)~012b0e.md) — Removes the keys and values from the specified persistent domain.
- [`removeVolatileDomain(forName:)`](removevolatiledomain(forname_)~3d7be6.md) — Removes the keys and values from the specified volatile domain.
