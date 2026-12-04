---
title: "CSSearchableItem.UpdateListenerOptions"
path: /documentation/corespotlight/cssearchableitem/updatelisteneroptions-swift.struct
url: https://developer.apple.com/documentation/corespotlight/cssearchableitem/updatelisteneroptions-swift.struct
kind: struct
module: Core Spotlight
platforms: "iOS 18.4+, iPadOS 18.4+, Mac Catalyst 18.4+, macOS 15.4+, visionOS 2.4+"
---

# CSSearchableItem.UpdateListenerOptions

*Structure*

The options to generate summarization or prioritization information for a searchable item.

**Availability:** iOS 18.4+, iPadOS 18.4+, Mac Catalyst 18.4+, macOS 15.4+, visionOS 2.4+

```swift
struct UpdateListenerOptions
```

## Overview

When you configure a [`CSSearchableItem`](../cssearchableitem.md) with a listener option, Core Spotlight conveys your request to Apple Intelligence, which is responsible for generating the information. When the information becomes available, Core Spotlight updates the item and reports the change to the [`searchableItemsDidUpdate(_:)`](../cssearchableindexdelegate/searchableitemsdidupdate(__)~a71c23.md) method of your index’s delegate. If your app isn’t running but has a CoreSpotlight delegate app extension, the system calls your app extension’s implementation of this method instead.

## Topics

### Getting the listener options structure

- [`init(rawValue:)`](updatelisteneroptions-swift.struct/init(rawvalue_)~856649.md) — An unsigned integer that describes the listener options.

### Getting the listener options attributes

- [`summarization`](updatelisteneroptions-swift.struct/summarization.md) — An option to summarize the contents of your searchable item. Specify this option only for items that contain emails, messages, or audio transcripts.
- [`priority`](updatelisteneroptions-swift.struct/priority.md) — An option to classify the priority of SMS message content. Specify this option only if your item contains messages.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Setting attributes on a searchable item

- [`uniqueIdentifier`](uniqueidentifier.md) — The value that uniquely identifies the searchable item within your app.
- [`domainIdentifier`](domainidentifier.md) — An optional identifier that represents the domain or owner of the item.
- [`attributeSet`](attributeset.md) — The set of attributes that contain metadata associated with the item in a [`CSSearchableItemAttributeSet`](../cssearchableitemattributeset.md) object.
- [`expirationDate`](expirationdate.md) — The date after which the searchable item should no longer exist.
- [`isUpdate`](isupdate.md) — A Boolean value that indicates whether to treat the item as an update instead of a new item.
- [`updateListenerOptions`](updatelisteneroptions-swift.property.md) — The types of notifications to request from Spotlight.
