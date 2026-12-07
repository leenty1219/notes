---
title: "ResolverSpecificationBuilder"
path: /documentation/appintents/resolverspecificationbuilder
url: https://developer.apple.com/documentation/appintents/resolverspecificationbuilder
kind: enum
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# ResolverSpecificationBuilder

*Enumeration*

A result builder that declaratively specifies a set of resolvers.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
@resultBuilder enum ResolverSpecificationBuilder<Property> where Property : _IntentValue
```

## Topics

### Building the resolver specification

- [`buildBlock()`](resolverspecificationbuilder/buildblock().md)
- [`buildBlock(_:)`](resolverspecificationbuilder/buildblock(__)~3ad7cd.md)
- [`buildBlock(_:_:)`](resolverspecificationbuilder/buildblock(____)~266e03.md)
- [`buildBlock(_:_:_:)`](resolverspecificationbuilder/buildblock(______)~4e28c0.md)
- [`buildBlock(_:_:_:_:)`](resolverspecificationbuilder/buildblock(________)~a00974.md)
- [`buildBlock(_:_:_:_:_:)`](resolverspecificationbuilder/buildblock(__________)~e7c746.md)
- [`buildBlock(_:_:_:_:_:_:)`](resolverspecificationbuilder/buildblock(____________)~499789.md)
- [`buildBlock(_:_:_:_:_:_:_:)`](resolverspecificationbuilder/buildblock(______________)~c8ee34.md)
- [`buildBlock(_:_:_:_:_:_:_:_:)`](resolverspecificationbuilder/buildblock(________________)~0f5316.md)
- [`buildBlock(_:_:_:_:_:_:_:_:_:)`](resolverspecificationbuilder/buildblock(__________________)~6038ef.md)

### Structures

- [`ResolverSpecificationBuilder.Specification`](resolverspecificationbuilder/specification.md)

### Type Methods

- [`buildBlock(_:_:_:_:_:_:_:_:_:_:)`](resolverspecificationbuilder/buildblock(____________________)~d8113f.md)
- [`buildBlock(_:_:_:_:_:_:_:_:_:_:_:)`](resolverspecificationbuilder/buildblock(______________________)~881fbd.md)
- [`buildBlock(_:_:_:_:_:_:_:_:_:_:_:_:)`](resolverspecificationbuilder/buildblock(________________________)~cd10dc.md)
- [`buildBlock(_:_:_:_:_:_:_:_:_:_:_:_:_:)`](resolverspecificationbuilder/buildblock(__________________________)~e23116.md)
- [`buildBlock(_:_:_:_:_:_:_:_:_:_:_:_:_:_:)`](resolverspecificationbuilder/buildblock(____________________________)~5efee7.md)
- [`buildBlock(_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:)`](resolverspecificationbuilder/buildblock(______________________________)~061ec2.md)
- [`buildExpression(_:)`](resolverspecificationbuilder/buildexpression(__)~e4634c.md)
- [`buildPartialBlock(accumulated:next:)`](resolverspecificationbuilder/buildpartialblock(accumulated_next_)~bea8d3.md)
- [`buildPartialBlock(first:)`](resolverspecificationbuilder/buildpartialblock(first_)~248f15.md)

## See Also

### Managing the resolution process

- [`ResolverSpecification`](resolverspecification.md) — An internal type that a resolver uses to convert data values.
- [`EmptyResolverSpecification`](emptyresolverspecification.md)
- [`StringSearchCriteriaFromStringResolverSpecificification`](stringsearchcriteriafromstringresolverspecificification.md) — An internal type that a resolver uses to convert data values.
