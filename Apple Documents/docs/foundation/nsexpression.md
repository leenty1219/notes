---
title: "NSExpression"
path: /documentation/foundation/nsexpression
url: https://developer.apple.com/documentation/foundation/nsexpression
kind: class
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSExpression

*Class*

An expression for use in a comparison predicate.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSExpression
```

## Overview

Comparison operations in an [`NSPredicate`](nspredicate.md) derive from two expressions as instances of the [`NSExpression`](nsexpression.md) class. You create expressions for constant values, key paths, and so on.

Generally, anywhere in the [`NSExpression`](nsexpression.md) class hierarchy where there’s a composite API and subtypes that may only reasonably respond to a subset of that API, invoking a method that doesn’t make sense for that subtype throws an exception.

### Aggregate Expressions

[`NSExpression.ExpressionType.aggregate`](nsexpression/expressiontype-swift.enum/aggregate.md) allows you to create predicates containing expressions that evaluate to collections that contain further expressions. The collection may be an [`NSArray`](nsarray.md), [`NSSet`](nsset.md), or [`NSDictionary`](nsdictionary.md) object.

Core Data doesn’t support aggregate expressions.

### Subquery Expressions

The [`NSExpression.ExpressionType.subquery`](nsexpression/expressiontype-swift.enum/subquery.md) creates a subexpression that returns a subset of a collection of objects. This allows you to create sophisticated queries across relationships, such as a search for multiple correlated values on the destination object of a relationship.

### Set Expressions

The set expressions ([`NSExpression.ExpressionType.unionSet`](nsexpression/expressiontype-swift.enum/unionset.md), [`NSExpression.ExpressionType.intersectSet`](nsexpression/expressiontype-swift.enum/intersectset.md), and [`NSExpression.ExpressionType.minusSet`](nsexpression/expressiontype-swift.enum/minusset.md)) combine results in a manner similar to the [`NSSet`](nsset.md) methods.

Both sides of these expressions must evaluate to a collection; the left side must evaluate to an `NSSet` object, and the right side can be any other collection type.

```objc
(expression UNION expression)
(expression INTERSECT expression)
(expression MINUS expression)
```

Core Data doesn’t support set expressions.

### Function Expressions

In macOS 10.4, [`NSExpression`](nsexpression.md) only supports a predefined set of functions: `sum`, `count`, `min`, `max`, and `average`. You access these predefined functions in the predicate syntax using custom keywords (for example, `MAX(1, 5, 10)`).

In macOS 10.5 and later, function expressions also support arbitrary method invocations. To implement this extended functionality, use the syntax `FUNCTION(receiver, selectorName, arguments, ...),` as in the following example:

```objc
FUNCTION(@"/Developer/Tools/otest", @"lastPathComponent") => @"otest"
```

All methods must take one or more `id` arguments and return an `id` value, although you can use the `CAST` expression to convert datatypes with lossy string representations (for example, `CAST(####, "NSDate")`). macOS 10.5 extends the `CAST` expression to provide support for casting to classes for use in creating receivers for function expressions.

Although Core Data supports evaluation of the predefined functions, it doesn’t support the evaluation of custom predicate functions in the persistent stores (during a fetch).

## Topics

### Creating an Expression

- [`init(expressionType:)`](nsexpression/init(expressiontype_)~5d30a8.md) — Creates the expression with the specified expression type.
- [`init(format:argumentArray:)`](nsexpression/init(format_argumentarray_)~a031c4.md) — Creates the expression with the specified expression format and array of arguments.
- [`init(format:arguments:)`](nsexpression/init(format_arguments_)~4e9e4b.md) — Creates the expression with the specified expression format and arguments list.
- [`init(format:_:)`](nsexpression/init(format___)~6afb4e.md) — Creates the expression with the expression format and arguments list you specify.
- [`init(coder:)`](nsexpression/init(coder_)~4dd5ba.md) — Creates an expression by decoding from the coder you specify.

### Creating an Expression for a Value

- [`init(forConstantValue:)`](nsexpression/init(forconstantvalue_)~3faa77.md) — Creates an expression that represents a specified constant value.
- [`expressionForEvaluatedObject()`](nsexpression/expressionforevaluatedobject().md) — Creates an expression that represents the object you’re evaluating.
- [`init(forKeyPath:)`](nsexpression/init(forkeypath_)-1aqf5~9bffc3.md) — Creates an expression that invokes the value function with a specified key path.
- [`init(forVariable:)`](nsexpression/init(forvariable_)~af43cf.md) — Creates an expression that extracts a value from the variable bindings dictionary for a specified key.
- [`init(forKeyPath:)`](nsexpression/init(forkeypath_)-98by~2c750b.md) — Creates an expression using a key path you specify.
- [`expressionForAnyKey()`](nsexpression/expressionforanykey().md) — Creates an expression that represents any key for a Spotlight query.

### Creating a Collection Expression

- [`init(forAggregate:)`](nsexpression/init(foraggregate_)~02457e.md) — Creates an aggregate expression for a specified collection.
- [`init(forUnionSet:with:)`](nsexpression/init(forunionset_with_)~5caefb.md) — Creates an expression object that represents the union of a specified set and collection.
- [`init(forIntersectSet:with:)`](nsexpression/init(forintersectset_with_)~f406f1.md) — Creates an expression object that represents the intersection of a specified set and collection.
- [`init(forMinusSet:with:)`](nsexpression/init(forminusset_with_)~3a2113.md) — Creates an expression object that represents the subtraction of a specified collection from a specified set.

### Creating a Subquery

- [`init(forSubquery:usingIteratorVariable:predicate:)`](nsexpression/init(forsubquery_usingiteratorvariable_predicate_)~02807c.md) — Creates an expression that filters a collection by storing elements in the collection in a specified variable and keeping the elements that the qualifier returns as true.

### Creating a Conditional Expression

- [`init(forConditional:trueExpression:falseExpression:)`](nsexpression/init(forconditional_trueexpression_falseexpression_)~4d6d76.md) — Creates an expression that returns a result, depending on the value of predicate.

### Creating an Expression Using Blocks

- [`init(block:arguments:)`](nsexpression/init(block_arguments_)~eaffc9.md) — Creates an expression object that uses the block for evaluating objects.

### Creating an Expression for a Function

- [`init(forFunction:arguments:)`](nsexpression/init(forfunction_arguments_)~7a2bdc.md) — Creates an expression that invokes one of the predefined functions.
- [`init(forFunction:selectorName:arguments:)`](nsexpression/init(forfunction_selectorname_arguments_)~91ca55.md) — Creates an expression that returns the result of invoking a selector with a specified name using specified arguments.

### Getting Information About an Expression

- [`arguments`](nsexpression/arguments.md) — The arguments for the expression.
- [`collection`](nsexpression/collection.md) — The collection of expressions in an aggregate expression, or the collection element of a subquery expression.
- [`constantValue`](nsexpression/constantvalue.md) — The constant value of the expression.
- [`expressionType`](nsexpression/expressiontype-swift.property.md) — The expression type for the expression.
- [`NSExpression.ExpressionType`](nsexpression/expressiontype-swift.enum.md) — Defines the possible types of an expression.
- [`function`](nsexpression/function.md) — The function for the expression.
- [`keyPath`](nsexpression/keypath.md) — The key path for the expression.
- [`operand`](nsexpression/operand.md) — The operand for the expression.
- [`predicate`](nsexpression/predicate.md) — The predicate of a subquery expression.
- [`left`](nsexpression/left.md) — The left expression of an aggregate expression.
- [`right`](nsexpression/right.md) — The right expression of an aggregate expression.
- [`variable`](nsexpression/variable.md) — The variable for the expression.

### Evaluating an Expression

- [`expressionValue(with:context:)`](nsexpression/expressionvalue(with_context_)~274361.md) — Evaluates an expression using a specified object and context.
- [`allowEvaluation()`](nsexpression/allowevaluation().md) — Forces a securely decoded expression to allow evaluation.
- [`false`](nsexpression/false.md) — An expression to evalutate if a conditional expression’s predicate evaluates to false.
- [`true`](nsexpression/true.md) — An expression to evalutate if a conditional expression’s predicate evaluates to true.

### Accessing the Expression Block

- [`expressionBlock`](nsexpression/expressionblock.md) — The block that executes to evaluate the expression.

### Initializers

- [`init(_:)`](nsexpression/init(__)~00a2b9.md)
- [`init(forBlock:arguments:)`](nsexpression/init(forblock_arguments_)~88d097.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Filltering

- [`Predicate`](predicate.md) — A logical condition used to test a set of input values for searching or filtering.
- [`PredicateError`](predicateerror.md) — An error thrown while evaluating a predicate.
- [`PredicateCodableConfiguration`](predicatecodableconfiguration.md) — A specification of the expected types and key paths found in an archived predicate.
- [`PredicateCodableKeyPathProviding`](predicatecodablekeypathproviding.md) — A type that provides the expected key paths found in an archived predicate.
- [`PredicateExpression`](predicateexpression.md) — A component expression that makes up part of a predicate.
- [`StandardPredicateExpression`](standardpredicateexpression.md) — A component expression that makes up part of a predicate, and that’s supported by the standard predicate type.
- [`PredicateExpressions`](predicateexpressions.md) — The expressions that make up a predicate.
- [`PredicateBindings`](predicatebindings.md) — A mapping from a predicates’s input variables to their values.
- [`NSPredicate`](nspredicate.md) — A definition of logical conditions for constraining a search for a fetch or for in-memory filtering.
- [`NSComparisonPredicate`](nscomparisonpredicate.md) — A specialized predicate for comparing expressions.
- [`NSCompoundPredicate`](nscompoundpredicate.md) — A specialized predicate that evaluates logical combinations of other predicates.
