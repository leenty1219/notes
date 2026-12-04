---
title: "givenName"
path: /documentation/foundation/nspersonnamecomponents/givenname
url: https://developer.apple.com/documentation/foundation/nspersonnamecomponents/givenname
kind: property
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# givenName

*Instance Property*

Name bestowed upon an individual to differentiate them from other members of a group that share a family name *(for example, “Johnathan”)*.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var givenName: String? { get set }
```

## Discussion

In some locales, this is also known as a “first name” or “forename.”

## See Also

### Accessing Person Name Components

- [`namePrefix`](nameprefix.md) — The portion of a name’s full form of address that precedes the name itself *(for example, “Dr.,” “Mr.,” “Ms.”)*.
- [`middleName`](middlename.md) — Secondary name bestowed upon an individual to differentiate them from others that have the same given name *(for example, “Maple”)*.
- [`familyName`](familyname.md) — Name bestowed upon an individual to denote membership in a group or family. *(for example, “Appleseed”)*.
- [`nameSuffix`](namesuffix.md) — The portion of a name’s full form of address that follows the name itself *(for example, “Esq.,” “Jr.,” “Ph.D.”)*.
- [`nickname`](nickname.md) — Name substituted for the purposes of familiarity *(for example, “Johnny”)*.
- [`phoneticRepresentation`](phoneticrepresentation.md) — The phonetic representation name components of the receiver.
