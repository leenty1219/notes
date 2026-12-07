---
title: "buildPartialBlock(accumulated:next:)"
path: /documentation/appintents/resolverspecificationbuilder/buildpartialblock(accumulated:next:)
url: https://developer.apple.com/documentation/appintents/resolverspecificationbuilder/buildpartialblock(accumulated:next:)
kind: method
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# buildPartialBlock(accumulated:next:)

*Type Method*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
static func buildPartialBlock<each Accumulated, R>(accumulated: ResolverSpecificationBuilder<Property>.Specification<Property, repeat each Accumulated>, next: R) -> ResolverSpecificationBuilder<Property>.Specification<Property, repeat each Accumulated, R> where repeat each Accumulated : Resolver, R : Resolver
```
