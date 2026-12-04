---
title: "init(appEntity:priority:)"
path: /documentation/corespotlight/cssearchableitem/init(appentity:priority:)-7xlow
url: https://developer.apple.com/documentation/corespotlight/cssearchableitem/init(appentity:priority:)-7xlow
kind: init
module: Core Spotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# init(appEntity:priority:)

*Initializer*

Initializes a new searchable item with the relevant fields populated from the provided app entity. Resolves deferred properties before indexing.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
convenience init<Entity>(appEntity: Entity, priority: Int) async where Entity : IndexedEntity
```

## Parameters

- `appEntity`: The app entity to use for initialization.
- `priority`: The importance of this item compared to the other donated items.

## See Also

### Getting a searchable item

- [`init(uniqueIdentifier:domainIdentifier:attributeSet:)`](init(uniqueidentifier_domainidentifier_attributeset_)~c7ec0e.md) — Returns a searchable item associated with the specified identifier, domain identifier, and attribute set.
- [`init(appEntity:)`](init(appentity_)-3hv5~80fac2.md) — Initializes a new searchable item with the relevant fields populated from the provided app entity. Resolves deferred properties before indexing.
- [`init(appEntity:)`](init(appentity_)-89ehq~2176ee.md) — Initializes a new searchable item with the relevant fields populated from the provided app entity.
- [`init(appEntity:priority:)`](init(appentity_priority_)-7h9s~7d4805.md) — Initializes a new searchable item with the relevant fields populated from the provided app entity.
- [`init(coder:)`](init(coder_)~4dd5ba.md)
