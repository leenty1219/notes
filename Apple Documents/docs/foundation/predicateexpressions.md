---
title: "PredicateExpressions"
path: /documentation/foundation/predicateexpressions
url: https://developer.apple.com/documentation/foundation/predicateexpressions
kind: enum
module: Foundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# PredicateExpressions

*Enumeration*

The expressions that make up a predicate.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
@frozen enum PredicateExpressions
```

## Overview

Don’t use this type directly.  When you call the `Predicate(_:)` macro in your code, the  expansion of that macro produces these values.

## Topics

### Structures

- [`PredicateExpressions.Arithmetic`](predicateexpressions/arithmetic.md)
- [`PredicateExpressions.ClosedRange`](predicateexpressions/closedrange.md)
- [`PredicateExpressions.CollectionContainsCollection`](predicateexpressions/collectioncontainscollection.md)
- [`PredicateExpressions.CollectionIndexSubscript`](predicateexpressions/collectionindexsubscript.md)
- [`PredicateExpressions.CollectionRangeSubscript`](predicateexpressions/collectionrangesubscript.md)
- [`PredicateExpressions.Comparison`](predicateexpressions/comparison.md)
- [`PredicateExpressions.Conditional`](predicateexpressions/conditional.md)
- [`PredicateExpressions.ConditionalCast`](predicateexpressions/conditionalcast.md)
- [`PredicateExpressions.Conjunction`](predicateexpressions/conjunction.md)
- [`PredicateExpressions.DictionaryKeyDefaultValueSubscript`](predicateexpressions/dictionarykeydefaultvaluesubscript.md)
- [`PredicateExpressions.DictionaryKeySubscript`](predicateexpressions/dictionarykeysubscript.md)
- [`PredicateExpressions.Disjunction`](predicateexpressions/disjunction.md)
- [`PredicateExpressions.Equal`](predicateexpressions/equal.md)
- [`PredicateExpressions.ExpressionEvaluate`](predicateexpressions/expressionevaluate.md)
- [`PredicateExpressions.Filter`](predicateexpressions/filter.md)
- [`PredicateExpressions.FloatDivision`](predicateexpressions/floatdivision.md)
- [`PredicateExpressions.ForceCast`](predicateexpressions/forcecast.md)
- [`PredicateExpressions.ForcedUnwrap`](predicateexpressions/forcedunwrap.md)
- [`PredicateExpressions.IntDivision`](predicateexpressions/intdivision.md)
- [`PredicateExpressions.IntRemainder`](predicateexpressions/intremainder.md)
- [`PredicateExpressions.KeyPath`](predicateexpressions/keypath.md)
- [`PredicateExpressions.Negation`](predicateexpressions/negation.md)
- [`PredicateExpressions.NilCoalesce`](predicateexpressions/nilcoalesce.md)
- [`PredicateExpressions.NilLiteral`](predicateexpressions/nilliteral.md)
- [`PredicateExpressions.NotEqual`](predicateexpressions/notequal.md)
- [`PredicateExpressions.OptionalFlatMap`](predicateexpressions/optionalflatmap.md)
- [`PredicateExpressions.PredicateEvaluate`](predicateexpressions/predicateevaluate.md)
- [`PredicateExpressions.PredicateRegex`](predicateexpressions/predicateregex.md)
- [`PredicateExpressions.Range`](predicateexpressions/range.md)
- [`PredicateExpressions.RangeExpressionContains`](predicateexpressions/rangeexpressioncontains.md)
- [`PredicateExpressions.SequenceAllSatisfy`](predicateexpressions/sequenceallsatisfy.md)
- [`PredicateExpressions.SequenceContains`](predicateexpressions/sequencecontains.md)
- [`PredicateExpressions.SequenceContainsWhere`](predicateexpressions/sequencecontainswhere.md)
- [`PredicateExpressions.SequenceMaximum`](predicateexpressions/sequencemaximum.md)
- [`PredicateExpressions.SequenceMinimum`](predicateexpressions/sequenceminimum.md)
- [`PredicateExpressions.SequenceStartsWith`](predicateexpressions/sequencestartswith.md)
- [`PredicateExpressions.StringCaseInsensitiveCompare`](predicateexpressions/stringcaseinsensitivecompare.md)
- [`PredicateExpressions.StringContainsRegex`](predicateexpressions/stringcontainsregex.md)
- [`PredicateExpressions.StringLocalizedCompare`](predicateexpressions/stringlocalizedcompare.md)
- [`PredicateExpressions.StringLocalizedStandardContains`](predicateexpressions/stringlocalizedstandardcontains.md)
- [`PredicateExpressions.TypeCheck`](predicateexpressions/typecheck.md)
- [`PredicateExpressions.UnaryMinus`](predicateexpressions/unaryminus.md)
- [`PredicateExpressions.Value`](predicateexpressions/value.md)
- [`PredicateExpressions.Variable`](predicateexpressions/variable.md)
- [`PredicateExpressions.VariableID`](predicateexpressions/variableid.md)

### Type Methods

- [`build_Arg(_:)`](predicateexpressions/build_arg(__)-2e8wt~c49167.md)
- [`build_Arg(_:)`](predicateexpressions/build_arg(__)-4nz6o~b08e90.md)
- [`build_Arg(_:)`](predicateexpressions/build_arg(__)-8jd6q~ce34ed.md)
- [`build_Arithmetic(lhs:rhs:op:)`](predicateexpressions/build_arithmetic(lhs_rhs_op_)~de83a0.md)
- [`build_ClosedRange(lower:upper:)`](predicateexpressions/build_closedrange(lower_upper_)~8424ce.md)
- [`build_Comparison(lhs:rhs:op:)`](predicateexpressions/build_comparison(lhs_rhs_op_)~fd29e7.md)
- [`build_Conditional(_:_:_:)`](predicateexpressions/build_conditional(______)~827674.md)
- [`build_Conjunction(lhs:rhs:)`](predicateexpressions/build_conjunction(lhs_rhs_)~62e4a1.md)
- [`build_Disjunction(lhs:rhs:)`](predicateexpressions/build_disjunction(lhs_rhs_)~debb40.md)
- [`build_Division(lhs:rhs:)`](predicateexpressions/build_division(lhs_rhs_)-5mg1h~c460a4.md)
- [`build_Division(lhs:rhs:)`](predicateexpressions/build_division(lhs_rhs_)-958g1~5a1e2e.md)
- [`build_Equal(lhs:rhs:)`](predicateexpressions/build_equal(lhs_rhs_)~60591f.md)
- [`build_ForcedUnwrap(_:)`](predicateexpressions/build_forcedunwrap(__)~056867.md)
- [`build_KeyPath(root:keyPath:)`](predicateexpressions/build_keypath(root_keypath_)~384576.md)
- [`build_Negation(_:)`](predicateexpressions/build_negation(__)~e04fa8.md)
- [`build_NilCoalesce(lhs:rhs:)`](predicateexpressions/build_nilcoalesce(lhs_rhs_)~950480.md)
- [`build_NilLiteral()`](predicateexpressions/build_nilliteral().md)
- [`build_NotEqual(lhs:rhs:)`](predicateexpressions/build_notequal(lhs_rhs_)~6eb251.md)
- [`build_Range(lower:upper:)`](predicateexpressions/build_range(lower_upper_)~6da36c.md)
- [`build_Remainder(lhs:rhs:)`](predicateexpressions/build_remainder(lhs_rhs_)~1c2af6.md)
- [`build_UnaryMinus(_:)`](predicateexpressions/build_unaryminus(__)~fcb770.md)
- [`build_allSatisfy(_:_:)`](predicateexpressions/build_allsatisfy(____)~844dcc.md)
- [`build_caseInsensitiveCompare(_:_:)`](predicateexpressions/build_caseinsensitivecompare(____)~a29042.md)
- [`build_contains(_:_:)`](predicateexpressions/build_contains(____)-18oc3~299c81.md)
- [`build_contains(_:_:)`](predicateexpressions/build_contains(____)-9bwzx~7e3aac.md)
- [`build_contains(_:_:)`](predicateexpressions/build_contains(____)-9ferb~e5a205.md)
- [`build_contains(_:_:)`](predicateexpressions/build_contains(____)-9ulrw~af6502.md)
- [`build_contains(_:where:)`](predicateexpressions/build_contains(__where_)~9e1555.md)
- [`build_evaluate(_:_:)`](predicateexpressions/build_evaluate(____)-33oeu~ec04b5.md)
- [`build_evaluate(_:_:)`](predicateexpressions/build_evaluate(____)-6h1h~8b89f1.md)
- [`build_filter(_:_:)`](predicateexpressions/build_filter(____)~d1e829.md)
- [`build_flatMap(_:_:)`](predicateexpressions/build_flatmap(____)-7d3x7~5f90db.md)
- [`build_flatMap(_:_:)`](predicateexpressions/build_flatmap(____)-kcbs~39b98f.md)
- [`build_localizedCompare(_:_:)`](predicateexpressions/build_localizedcompare(____)~f05d71.md)
- [`build_localizedStandardContains(_:_:)`](predicateexpressions/build_localizedstandardcontains(____)~0c8ef3.md)
- [`build_max(_:)`](predicateexpressions/build_max(__)~b9bcb0.md)
- [`build_min(_:)`](predicateexpressions/build_min(__)~b92078.md)
- [`build_starts(_:with:)`](predicateexpressions/build_starts(__with_)~0acb8d.md)
- [`build_subscript(_:_:)`](predicateexpressions/build_subscript(____)-61z8t~7b18c2.md)
- [`build_subscript(_:_:)`](predicateexpressions/build_subscript(____)-8f5bl~40bf3b.md)
- [`build_subscript(_:_:)`](predicateexpressions/build_subscript(____)-are7~311c8a.md)
- [`build_subscript(_:_:default:)`](predicateexpressions/build_subscript(____default_)~e79b12.md)

### Enumerations

- [`PredicateExpressions.ArithmeticOperator`](predicateexpressions/arithmeticoperator.md)
- [`PredicateExpressions.ComparisonOperator`](predicateexpressions/comparisonoperator.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.

## See Also

### Filltering

- [`Predicate`](predicate.md) — A logical condition used to test a set of input values for searching or filtering.
- [`PredicateError`](predicateerror.md) — An error thrown while evaluating a predicate.
- [`PredicateCodableConfiguration`](predicatecodableconfiguration.md) — A specification of the expected types and key paths found in an archived predicate.
- [`PredicateCodableKeyPathProviding`](predicatecodablekeypathproviding.md) — A type that provides the expected key paths found in an archived predicate.
- [`PredicateExpression`](predicateexpression.md) — A component expression that makes up part of a predicate.
- [`StandardPredicateExpression`](standardpredicateexpression.md) — A component expression that makes up part of a predicate, and that’s supported by the standard predicate type.
- [`PredicateBindings`](predicatebindings.md) — A mapping from a predicates’s input variables to their values.
- [`NSPredicate`](nspredicate.md) — A definition of logical conditions for constraining a search for a fetch or for in-memory filtering.
- [`NSExpression`](nsexpression.md) — An expression for use in a comparison predicate.
- [`NSComparisonPredicate`](nscomparisonpredicate.md) — A specialized predicate for comparing expressions.
- [`NSCompoundPredicate`](nscompoundpredicate.md) — A specialized predicate that evaluates logical combinations of other predicates.
