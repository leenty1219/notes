---
title: "CSSearchableItem"
path: /documentation/corespotlight/cssearchableitem
url: https://developer.apple.com/documentation/corespotlight/cssearchableitem
kind: class
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# CSSearchableItem

*Class*

The details of your app-specific content that someone might search for on their devices.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
class CSSearchableItem
```

## Mentioned in

- [Generating summary and priority data for indexed items](generating-summary-and-priority-data-for-indexed-items.md)
- [Adding your app’s content to Spotlight indexes](adding-your-app-s-content-to-spotlight-indexes.md)
- [Making your indexed content available to Foundation Models](making-your-indexed-content-available-to-foundation-models.md)
- [Searching for information in your app](searching-for-information-in-your-app.md)

## Overview

A `CSSearchableItem` uniquely identifies a part of your app’s content, and provides the metadata that Spotlight indexes and uses to find that content later. As part of indexing your app’s content, you create searchable items and fill them with details about your app’s content and where to find it. After indexing the content, you can then execute queries using the Core Spotlight APIs to find the items you indexed. People can also use the system’s Spotlight search interface to find your app’s content.

When you create or update content in your app, create a `CSSearchableItem` for that content if you want it to be searchable. A searchable item contains identification strings you use to locate that item in your content and a [`CSSearchableItemAttributeSet`](cssearchableitemattributeset.md) object with details about the item. For the metadata, you typically want to provide values for the [`title`](cssearchableitemattributeset/title.md), [`displayName`](cssearchableitemattributeset/displayname.md), and [`contentType`](cssearchableitemattributeset/contenttype.md) attributes at a minimum. If you’re indexing a file on disk, provide a value for the [`contentURL`](cssearchableitemattributeset/contenturl.md) attribute. Fill in as many other attributes as makes sense for the content you’re indexing.

After creating a searchable item, index it using a [`CSSearchableIndex`](cssearchableindex.md) object. As you update your app’s content, update your `CSSearchableItem` objects for that content and index them right away. If you delete content, similarly delete the searchable items from the index. Keeping your app’s indexes current ensures that searches return valid information. For more information on indexing your content, see [Adding your app’s content to Spotlight indexes](adding-your-app-s-content-to-spotlight-indexes.md).

## Topics

### Getting a searchable item

- [`init(uniqueIdentifier:domainIdentifier:attributeSet:)`](cssearchableitem/init(uniqueidentifier_domainidentifier_attributeset_)~c7ec0e.md) — Returns a searchable item associated with the specified identifier, domain identifier, and attribute set.
- [`init(appEntity:)`](cssearchableitem/init(appentity_)-3hv5~80fac2.md) — Initializes a new searchable item with the relevant fields populated from the provided app entity. Resolves deferred properties before indexing.
- [`init(appEntity:)`](cssearchableitem/init(appentity_)-89ehq~2176ee.md) — Initializes a new searchable item with the relevant fields populated from the provided app entity.
- [`init(appEntity:priority:)`](cssearchableitem/init(appentity_priority_)-7h9s~7d4805.md) — Initializes a new searchable item with the relevant fields populated from the provided app entity.
- [`init(appEntity:priority:)`](cssearchableitem/init(appentity_priority_)-7xlow~ce19fb.md) — Initializes a new searchable item with the relevant fields populated from the provided app entity. Resolves deferred properties before indexing.
- [`init(coder:)`](cssearchableitem/init(coder_)~4dd5ba.md)

### Setting attributes on a searchable item

- [`uniqueIdentifier`](cssearchableitem/uniqueidentifier.md) — The value that uniquely identifies the searchable item within your app.
- [`domainIdentifier`](cssearchableitem/domainidentifier.md) — An optional identifier that represents the domain or owner of the item.
- [`attributeSet`](cssearchableitem/attributeset.md) — The set of attributes that contain metadata associated with the item in a [`CSSearchableItemAttributeSet`](cssearchableitemattributeset.md) object.
- [`expirationDate`](cssearchableitem/expirationdate.md) — The date after which the searchable item should no longer exist.
- [`isUpdate`](cssearchableitem/isupdate.md) — A Boolean value that indicates whether to treat the item as an update instead of a new item.
- [`updateListenerOptions`](cssearchableitem/updatelisteneroptions-swift.property.md) — The types of notifications to request from Spotlight.
- [`CSSearchableItem.UpdateListenerOptions`](cssearchableitem/updatelisteneroptions-swift.struct.md) — The options to generate summarization or prioritization information for a searchable item.

### Continuing a search or activity

- [`CSSearchableItemActionType`](cssearchableitemactiontype.md) — Indicates that the activity type to continue is related to a searchable item.
- [`CSSearchableItemActivityIdentifier`](cssearchableitemactivityidentifier.md) — The key you use to access a searchable item in a user activity object.
- [`CSQueryContinuationActionType`](csquerycontinuationactiontype.md) — Indicates that the activity type to continue is a search or query.
- [`CSSearchQueryString`](cssearchquerystring.md) — Provides the key for the current query in the info dictionary of the user activity object.

### Comparing items

- [`compare(byRank:)`](cssearchableitem/compare(byrank_)~144f29.md) — Compares two items by rank and returns the result.

### Associating an entity with an item

- [`associateAppEntity(_:priority:)`](cssearchableitem/associateappentity(__priority_)-6h7ym~8ccc31.md) — Associates an app entity with this searchable item. Resolves deferred properties before association.
- [`associateAppEntity(_:priority:)`](cssearchableitem/associateappentity(__priority_)-736lx~9cc8c7.md) — Associates an app entity with this searchable item.
- [`relatedAppEntityIdentifier`](cssearchableitem/relatedappentityidentifier.md) — The identifier of the related indexed entity for this searchable item.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Searchable items

- [`CSSearchableItemAttributeSet`](cssearchableitemattributeset.md) — The detailed metadata for a searchable item.
- [`CSCustomAttributeKey`](cscustomattributekey.md) — A key associated with a custom attribute for a searchable item.
- [`CSLocalizedString`](cslocalizedstring.md) — An object that displays localized text in search results related to your app.
- [`CSPerson`](csperson.md) — An object that represents a person in the context of search results.
