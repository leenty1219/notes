---
title: "init(uniqueIdentifier:domainIdentifier:attributeSet:)"
path: /documentation/corespotlight/cssearchableitem/init(uniqueidentifier:domainidentifier:attributeset:)
url: https://developer.apple.com/documentation/corespotlight/cssearchableitem/init(uniqueidentifier:domainidentifier:attributeset:)
kind: init
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# init(uniqueIdentifier:domainIdentifier:attributeSet:)

*Initializer*

Returns a searchable item associated with the specified identifier, domain identifier, and attribute set.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
init(uniqueIdentifier: String?, domainIdentifier: String?, attributeSet: CSSearchableItemAttributeSet)
```

## Parameters

- `uniqueIdentifier`: The unique identifier for the item. If you specify `NULL`, an identifier is generated automatically.
- `domainIdentifier`: An identifier for a domain, such as an album, that helps you group items together in a way that makes sense.
- `attributeSet`: A set of properties that specify the metadata you want to display about an item in a search result. See [`CSSearchableItemAttributeSet`](../cssearchableitemattributeset.md) for the types of properties you can use.

## Return Value

A searchable item that’s associated with the specified identifier, domain identifier, and attribute set.

## See Also

### Getting a searchable item

- [`init(appEntity:)`](init(appentity_)-3hv5~80fac2.md) — Initializes a new searchable item with the relevant fields populated from the provided app entity. Resolves deferred properties before indexing.
- [`init(appEntity:)`](init(appentity_)-89ehq~2176ee.md) — Initializes a new searchable item with the relevant fields populated from the provided app entity.
- [`init(appEntity:priority:)`](init(appentity_priority_)-7h9s~7d4805.md) — Initializes a new searchable item with the relevant fields populated from the provided app entity.
- [`init(appEntity:priority:)`](init(appentity_priority_)-7xlow~ce19fb.md) — Initializes a new searchable item with the relevant fields populated from the provided app entity. Resolves deferred properties before indexing.
- [`init(coder:)`](init(coder_)~4dd5ba.md)
