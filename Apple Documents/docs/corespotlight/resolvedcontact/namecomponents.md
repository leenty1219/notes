---
title: "nameComponents"
path: /documentation/corespotlight/resolvedcontact/namecomponents
url: https://developer.apple.com/documentation/corespotlight/resolvedcontact/namecomponents
kind: property
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# nameComponents

*Instance Property*

The contact’s names as a set of structured name components.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
var nameComponents: [PersonNameComponents]
```

## Discussion

Specify each distinct name as a separate [`PersonNameComponents`](../../foundation/personnamecomponents.md) type in the array.

## See Also

### Specifying the person’s name

- [`displayName`](displayname.md) — The name your app displays for the contact.
- [`names`](names.md) — Alternate names you use to refer to the contact.
