---
title: "ASImportableLinkedItem"
path: /documentation/authenticationservices/asimportablelinkeditem
url: https://developer.apple.com/documentation/authenticationservices/asimportablelinkeditem
kind: struct
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# ASImportableLinkedItem

*Structure*

A linked item for use in import and export.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
struct ASImportableLinkedItem
```

## Overview

A linked item serves as a reference to an item, and contains no data of its own.

This type is a representation of `LinkedItem` as defined in the Credential Exchange Format (CXF) specification. You can supply a JSON representation of a CXF `Item` to initialize an instance of this struct by using a [`JSONDecoder`](../foundation/jsondecoder.md) and calling [`decode(_:from:)`](../foundation/jsondecoder/decode(__from_)~4b90f4.md).

## Topics

### Creating a linked item

- [`init(item:account:)`](asimportablelinkeditem/init(item_account_)~c5c847.md) — Creates a linked item from the identifiers of an item and an account.

### Accessing linked item properties

- [`item`](asimportablelinkeditem/item.md) — The unique identifier of the item linked by this linked item.
- [`account`](asimportablelinkeditem/account.md) — The unique identifier of the account, if any, to which the linked item belongs.

## Relationships

### Conforms To

- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing collection properties

- [`id`](asimportablecollection/id.md) — A unique identifier for the collection.
- [`title`](asimportablecollection/title.md) — The title of the collection.
- [`subtitle`](asimportablecollection/subtitle.md) — The subtitle of the collection, if any.
- [`items`](asimportablecollection/items.md) — The items that are part of the collection.
- [`subcollections`](asimportablecollection/subcollections.md) — Subcollections that are part of the collection.
