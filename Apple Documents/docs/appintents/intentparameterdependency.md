---
title: "IntentParameterDependency"
path: /documentation/appintents/intentparameterdependency
url: https://developer.apple.com/documentation/appintents/intentparameterdependency
kind: class
module: App Intents
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# IntentParameterDependency

*Class*

A property wrapper that represents an app intent dependency you use to provide dynamic options.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
@propertyWrapper final class IntentParameterDependency<Intent> where Intent : AppIntent
```

## Overview

Use the `IntentParameterDependency` property wrapper for properties that represent dynamic options in your [`DynamicOptionsProvider`](dynamicoptionsprovider.md) implementations as shown in the following example:

```swift
struct SoupQuery: EntityStringQuery {
    @IntentParameterDependency<OrderSoup>(
        \.$quantity
    )
    var orderSoup

    func entities(matching string: String) async throws -> [Soup] {
        guard let orderSoup else {
            return []
        }
        return Soup.allSoups.filter {
            $0.name.contains(string) &&
            $0.availableQuantity >= orderSoup.quantity
        }
    }
}
```

## Topics

### Initializers

- [`init(_:)`](intentparameterdependency/init(__)~00a2b9.md)
- [`init(_:_:)`](intentparameterdependency/init(____)~2e71c0.md)
- [`init(_:_:_:)`](intentparameterdependency/init(______)~05e023.md)
- [`init(_:_:_:_:)`](intentparameterdependency/init(________)~2827cc.md)
- [`init(_:_:_:_:_:)`](intentparameterdependency/init(__________)~e3a00b.md)
- [`init(_:_:_:_:_:_:)`](intentparameterdependency/init(____________)~e9fa50.md)
- [`init(_:_:_:_:_:_:_:)`](intentparameterdependency/init(______________)~dec494.md)
- [`init(_:_:_:_:_:_:_:_:)`](intentparameterdependency/init(________________)~d94372.md)
- [`init(_:_:_:_:_:_:_:_:_:)`](intentparameterdependency/init(__________________)~df15e0.md)
- [`init(_:_:_:_:_:_:_:_:_:_:)`](intentparameterdependency/init(____________________)~805f73.md)
- [`init(_:_:_:_:_:_:_:_:_:_:_:)`](intentparameterdependency/init(______________________)~094bef.md)
- [`init(_:_:_:_:_:_:_:_:_:_:_:_:)`](intentparameterdependency/init(________________________)~2e49a0.md)
- [`init(_:_:_:_:_:_:_:_:_:_:_:_:_:)`](intentparameterdependency/init(__________________________)~05f594.md)
- [`init(_:_:_:_:_:_:_:_:_:_:_:_:_:_:)`](intentparameterdependency/init(____________________________)~a9859a.md)
- [`init(_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:)`](intentparameterdependency/init(______________________________)~41c89b.md)

### Instance Properties

- [`wrappedValue`](intentparameterdependency/wrappedvalue.md)

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Parameters

- [Adding parameters to an app intent](adding-parameters-to-an-app-intent.md) — Enable people to configure app intents with their custom input values.
- [`IntentParameter`](intentparameter.md) — A property wrapper that indicates the associated property is an input argument of the app intent.
- [`IntentParameterContext`](intentparametercontext.md) — A type that provides information about an associated parameter during value resolution.
- [`InputConnectionBehavior`](inputconnectionbehavior.md) — Describes the input behaviors for connecting a parameter to the output of the previous App Intent.
- [`DynamicOptionsProvider`](dynamicoptionsprovider.md) — An interface for providing a dynamic list of options for a parameter of your app intent.
- [Resolvers](resolvers.md) — Resolve the parameters of your app intents, and extend the standard resolution types to include your app’s custom types.
