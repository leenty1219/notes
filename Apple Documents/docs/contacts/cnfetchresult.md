---
title: "CNFetchResult"
path: /documentation/contacts/cnfetchresult
url: https://developer.apple.com/documentation/contacts/cnfetchresult
kind: class
module: Contacts
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+"
---

# CNFetchResult

*Class*

An object that represents the result of a change-history fetch request.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+

```swift
class CNFetchResult<ValueType> where ValueType : AnyObject
```

## Topics

### Accessing results

- [`currentHistoryToken`](cnfetchresult/currenthistorytoken.md) — An opaque token that indicates a point in history in the user’s Contacts database.
- [`value`](cnfetchresult/value.md) — The result of the fetch request, expressed as the value type you specify.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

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
- [`CNFetchRequest`](cnfetchrequest.md) — The base class for contact fetch requests.
- [`CNSaveRequest`](cnsaverequest.md) — An object that collects the changes you want to save to the user’s contacts database.
