---
title: "volatileDomainNames"
path: /documentation/foundation/userdefaults/volatiledomainnames
url: https://developer.apple.com/documentation/foundation/userdefaults/volatiledomainnames
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# volatileDomainNames

*Instance Property*

An array of identifiers for the volatile domains associated with the current object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var volatileDomainNames: [String] { get }
```

## Discussion

Each string in the array corresponds to one of the volatile domains this `UserDefaults` object searches. To get the contents of one of these domains, call the [`volatileDomain(forName:)`](volatiledomain(forname_)~cb5c5c.md) method.

## See Also

### Getting the domain names

- [`argumentDomain`](argumentdomain.md) — The identifier for the domain that contains command-line settings.
- [`globalDomain`](globaldomain.md) — The identifier for the domain that contains system-specified settings for all apps.
- [`registrationDomain`](registrationdomain.md) — The identifier for the domain that contains your app’s registered default values.
