---
title: "NSFetchRequestExpression"
path: /documentation/coredata/nsfetchrequestexpression
url: https://developer.apple.com/documentation/coredata/nsfetchrequestexpression
kind: class
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSFetchRequestExpression

*Class*

An expression that evaluates the result of a fetch request on a managed object context.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class NSFetchRequestExpression
```

## Overview

`NSFetchRequestExpression` inherits from [`NSExpression`](../foundation/nsexpression.md), which provides most of the basic behavior. The first argument must be an expression which evaluates to an `NSFetchRequest` object, and the second must be an expression which evaluates to an `NSManagedObjectContext` object. If you simply want the count for the request, the `countOnly` argument should be [`true`](../swift/true.md).

## Topics

### Creating a Fetch Request Expression

- [`expression(forFetch:context:countOnly:)`](nsfetchrequestexpression/expression(forfetch_context_countonly_)~e73d92.md) — Returns an expression which will evaluate to the result of executing a fetch request on a context.

### Examining a Fetch Request Expression

- [`requestExpression`](nsfetchrequestexpression/requestexpression.md) — The expression for the receiver’s fetch request.
- [`contextExpression`](nsfetchrequestexpression/contextexpression.md) — The expression for the receiver’s managed object context.
- [`isCountOnlyRequest`](nsfetchrequestexpression/iscountonlyrequest.md) — Returns a Boolean value that indicates whether the receiver represents a count-only fetch request.

### Constants

- [`NSFetchRequestExpressionType`](nsfetchrequestexpressiontype.md) — This constant specifies the fetch request expression type.

## Relationships

### Inherits From

- [`NSExpression`](../foundation/nsexpression.md) — An expression for use in a comparison predicate.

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
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Specifying Fetch Constraints

- [`predicate`](nsfetchrequest/predicate.md) — The predicate of the fetch request.
- [`fetchLimit`](nsfetchrequest/fetchlimit.md) — The fetch limit of the fetch request.
- [`fetchOffset`](nsfetchrequest/fetchoffset.md) — The fetch offset of the fetch request.
- [`fetchBatchSize`](nsfetchrequest/fetchbatchsize.md) — The batch size of the objects specified in the fetch request.
- [`affectedStores`](nsfetchrequest/affectedstores.md) — An array of persistent stores specified for the fetch request.
- [`NSExpressionDescription`](nsexpressiondescription.md) — An object that describes an expression to include with a fetch request.
- [`NSFetchedPropertyDescription`](nsfetchedpropertydescription.md) — A description object used to define which properties are fetched from Core Data.
