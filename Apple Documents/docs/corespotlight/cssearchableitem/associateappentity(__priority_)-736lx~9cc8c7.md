---
title: "associateAppEntity(_:priority:)"
path: /documentation/corespotlight/cssearchableitem/associateappentity(_:priority:)-736lx
url: https://developer.apple.com/documentation/corespotlight/cssearchableitem/associateappentity(_:priority:)-736lx
kind: method
module: Core Spotlight
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# associateAppEntity(_:priority:)

*Instance Method*

Associates an app entity with this searchable item.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
func associateAppEntity(_ appEntity: some IndexedEntity, priority: Int = 0)
```

## Parameters

- `appEntity`: The app entity that will be associated with this searchable item.
- `priority`: The importance of this item compared to the other donated items.

## See Also

### Associating an entity with an item

- [`associateAppEntity(_:priority:)`](associateappentity(__priority_)-6h7ym~8ccc31.md) — Associates an app entity with this searchable item. Resolves deferred properties before association.
- [`relatedAppEntityIdentifier`](relatedappentityidentifier.md) — The identifier of the related indexed entity for this searchable item.
