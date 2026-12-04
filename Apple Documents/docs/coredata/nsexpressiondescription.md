---
title: "NSExpressionDescription"
path: /documentation/coredata/nsexpressiondescription
url: https://developer.apple.com/documentation/coredata/nsexpressiondescription
kind: class
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSExpressionDescription

*Class*

An object that describes an expression to include with a fetch request.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class NSExpressionDescription
```

## Overview

An expression description describes a value that a fetch request returns, which doesn’t appear as an attribute or relationship on an entity. For example, expressions can aggregate data, or  transform an attribute’s value. You add expression descriptions to a fetch request using the [`propertiesToFetch`](nsfetchrequest/propertiestofetch.md) method.

> **Important**
>
>  Don’t add expression descriptions to the [`properties`](nsentitydescription/properties.md) array of [`NSEntityDescription`](nsentitydescription.md).

## Topics

### Configuring the Expression Description

- [`expression`](nsexpressiondescription/expression.md) — The expression to evaluate.
- [`resultType`](nsexpressiondescription/resulttype.md) — The attribute type of the expression’s result.
- [`expressionResultType`](nsexpressiondescription/expressionresulttype.md) — The attribute type of the expression’s result. *(deprecated)*

### Deprecated

- [Deprecated Symbols](nsexpressiondescription-deprecated-symbols.md) — Review unsupported symbols and their replacements.

## Relationships

### Inherits From

- [`NSPropertyDescription`](nspropertydescription.md) — A description of a single property belonging to an entity.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Specifying Fetch Constraints

- [`predicate`](nsfetchrequest/predicate.md) — The predicate of the fetch request.
- [`fetchLimit`](nsfetchrequest/fetchlimit.md) — The fetch limit of the fetch request.
- [`fetchOffset`](nsfetchrequest/fetchoffset.md) — The fetch offset of the fetch request.
- [`fetchBatchSize`](nsfetchrequest/fetchbatchsize.md) — The batch size of the objects specified in the fetch request.
- [`affectedStores`](nsfetchrequest/affectedstores.md) — An array of persistent stores specified for the fetch request.
- [`NSFetchRequestExpression`](nsfetchrequestexpression.md) — An expression that evaluates the result of a fetch request on a managed object context.
- [`NSFetchedPropertyDescription`](nsfetchedpropertydescription.md) — A description object used to define which properties are fetched from Core Data.
