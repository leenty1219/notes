---
title: "defaultContainerIdentifier()"
path: /documentation/contacts/cncontactstore/defaultcontaineridentifier()
url: https://developer.apple.com/documentation/contacts/cncontactstore/defaultcontaineridentifier()
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# defaultContainerIdentifier()

*Instance Method*

Returns the identifier of the default container.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
func defaultContainerIdentifier() -> String
```

## Return Value

The identifier of the default container.

## Discussion

This identifier can be used to fetch a default container. A default container is where the user wants new contacts to be added implicitly.

## See Also

### Fetching groups and containers

- [`groups(matching:)`](groups(matching_)~ec391d.md) — Fetches all groups matching the specified predicate.
- [`containers(matching:)`](containers(matching_)~ad245e.md) — Fetches all containers matching the specified predicate.
