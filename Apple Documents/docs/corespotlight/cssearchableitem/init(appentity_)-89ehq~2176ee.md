---
title: "init(appEntity:)"
path: /documentation/corespotlight/cssearchableitem/init(appentity:)-89ehq
url: https://developer.apple.com/documentation/corespotlight/cssearchableitem/init(appentity:)-89ehq
kind: init
module: Core Spotlight
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# init(appEntity:)

*Initializer*

Initializes a new searchable item with the relevant fields populated from the provided app entity.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
convenience init(appEntity: some IndexedEntity)
```

## Parameters

- `appEntity`: The app entity to use for initialization.

## See Also

### Getting a searchable item

- [`init(uniqueIdentifier:domainIdentifier:attributeSet:)`](init(uniqueidentifier_domainidentifier_attributeset_)~c7ec0e.md) — Returns a searchable item associated with the specified identifier, domain identifier, and attribute set.
- [`init(appEntity:)`](init(appentity_)-3hv5~80fac2.md) — Initializes a new searchable item with the relevant fields populated from the provided app entity. Resolves deferred properties before indexing.
- [`init(appEntity:priority:)`](init(appentity_priority_)-7h9s~7d4805.md) — Initializes a new searchable item with the relevant fields populated from the provided app entity.
- [`init(appEntity:priority:)`](init(appentity_priority_)-7xlow~ce19fb.md) — Initializes a new searchable item with the relevant fields populated from the provided app entity. Resolves deferred properties before indexing.
- [`init(coder:)`](init(coder_)~4dd5ba.md)
