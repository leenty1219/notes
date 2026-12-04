---
title: "CSIndexExtensionRequestHandler"
path: /documentation/corespotlight/csindexextensionrequesthandler
url: https://developer.apple.com/documentation/corespotlight/csindexextensionrequesthandler
kind: class
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# CSIndexExtensionRequestHandler

*Class*

An interface that implements an index-maintenance app extension.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
class CSIndexExtensionRequestHandler
```

## Mentioned in

- [Generating summary and priority data for indexed items](generating-summary-and-priority-data-for-indexed-items.md)

## Overview

The `CSIndexExtensionRequestHandler` class provides the main entry point for an index-maintenance app extension. If any issues arise with your app’s indexes and your app isn’t running, the system loads your app extension and looks for an implementation of this class. It instantiates the class it finds and uses it to perform any index-related maintenance.

Define a custom subclass of `CSIndexExtensionRequestHandler` in your app extension and implement methods of the [`CSSearchableIndexDelegate`](cssearchableindexdelegate.md) protocol in it. Use those methods to perform any required updates to your app’s index files. For example, use the [`searchableIndex(_:reindexAllSearchableItemsWithAcknowledgementHandler:)`](cssearchableindexdelegate/searchableindex(__reindexallsearchableitemswithacknowledgementhandler_)~bce4f8.md) method to reindex all items in your app.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CSSearchableIndexDelegate`](cssearchableindexdelegate.md) — A protocol that defines methods a delegate object or app extension uses to handle communication from the on-device index.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSExtensionRequestHandling`](../foundation/nsextensionrequesthandling.md) — The interface an app extension uses to respond to a request from a host app.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Spotlight app extensions

- [Regenerating your app’s indexes on demand](regenerating-your-app-s-indexes-on-demand.md) — Create an app extension to maintain your app’s indexes and regenerate them as needed.
- [`CSImportExtension`](csimportextension.md) — An object that provides searchable attributes for file types that the app supports.
