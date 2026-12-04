---
title: "init(appEntity:)"
path: /documentation/corespotlight/cssearchableitem/init(appentity:)-3hv5
url: https://developer.apple.com/documentation/corespotlight/cssearchableitem/init(appentity:)-3hv5
kind: init
module: Core Spotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# init(appEntity:)

*Initializer*

Initializes a new searchable item with the relevant fields populated from the provided app entity. Resolves deferred properties before indexing.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
convenience init(appEntity: some IndexedEntity) async
```

## Parameters

- `appEntity`: The app entity to use for initialization.

## See Also

### Getting a searchable item

- [`init(uniqueIdentifier:domainIdentifier:attributeSet:)`](init(uniqueidentifier_domainidentifier_attributeset_)~c7ec0e.md) — Returns a searchable item associated with the specified identifier, domain identifier, and attribute set.
- [`init(appEntity:)`](init(appentity_)-89ehq~2176ee.md) — Initializes a new searchable item with the relevant fields populated from the provided app entity.
- [`init(appEntity:priority:)`](init(appentity_priority_)-7h9s~7d4805.md) — Initializes a new searchable item with the relevant fields populated from the provided app entity.
- [`init(appEntity:priority:)`](init(appentity_priority_)-7xlow~ce19fb.md) — Initializes a new searchable item with the relevant fields populated from the provided app entity. Resolves deferred properties before indexing.
- [`init(coder:)`](init(coder_)~4dd5ba.md)
