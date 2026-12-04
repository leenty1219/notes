---
title: "CNFetchRequest"
path: /documentation/contacts/cnfetchrequest
url: https://developer.apple.com/documentation/contacts/cnfetchrequest
kind: class
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNFetchRequest

*Class*

The base class for contact fetch requests.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class CNFetchRequest
```

## Overview

To fetch contacts, use [`CNContactFetchRequest`](cncontactfetchrequest.md).

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`CNChangeHistoryFetchRequest`](cnchangehistoryfetchrequest.md) — An object that specifies the criteria for fetching change history.
- [`CNContactFetchRequest`](cncontactfetchrequest.md) — An object that defines the options to use when fetching contacts.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Fetch and save requests

- [`CNContactFetchRequest`](cncontactfetchrequest.md) — An object that defines the options to use when fetching contacts.
- [`CNFetchResult`](cnfetchresult.md) — An object that represents the result of a change-history fetch request.
- [`CNSaveRequest`](cnsaverequest.md) — An object that collects the changes you want to save to the user’s contacts database.
