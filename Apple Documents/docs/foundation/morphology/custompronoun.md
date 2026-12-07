---
title: "Morphology.CustomPronoun"
path: /documentation/foundation/morphology/custompronoun
url: https://developer.apple.com/documentation/foundation/morphology/custompronoun
kind: struct
module: Foundation
platforms: "iOS 15.0+ (deprecated 17.0), iPadOS 15.0+ (deprecated 17.0), Mac Catalyst 15.0+ (deprecated 17.0), macOS 12.0+ (deprecated 14.0), tvOS 15.0+ (deprecated 17.0), visionOS 1.0+, watchOS 8.0+ (deprecated 10.0)"
---

# Morphology.CustomPronoun

*Structure*

A custom pronoun behavior for use in a specific langauge.

**Availability:** iOS 15.0+ (deprecated 17.0), iPadOS 15.0+ (deprecated 17.0), Mac Catalyst 15.0+ (deprecated 17.0), macOS 12.0+ (deprecated 14.0), tvOS 15.0+ (deprecated 17.0), visionOS 1.0+, watchOS 8.0+ (deprecated 10.0)

```swift
struct CustomPronoun
```

## Overview

Set a [`Morphology.CustomPronoun`](custompronoun.md) instance on a [`Morphology`](../morphology.md) instance when you want to provide a langauge-specific customization of pronoun use in that language. Different languages have different requirements for the grammatical information needed to apply a custom pronoun, so you set custom pronoun behavior on a per-language basis.

The example below shows how to create English “ze” and “hir” custom pronouns:

```swift
let ze = Morphology.CustomPronoun()
ze.subjectForm = "ze"
ze.objectForm = "hir"
ze.possessiveForm = "hir"
ze.possessiveAdjectiveForm = "hir"
ze.reflexiveForm = "hirself"
```

[`Morphology.CustomPronoun`](custompronoun.md) only supports third-person pronouns. Use this feature when your app needs to refer to third parties with a specific pronoun.

## Topics

### Creating a Custom Pronoun

- [`init()`](custompronoun/init().md) — Creates an empty custom pronoun. *(deprecated)*

### Assessing Custom Pronoun Support

- [`isSupported(forLanguage:)`](custompronoun/issupported(forlanguage_)~d390e0.md) — Returns a Boolean value that indicates whether the given language supports setting custom pronouns. *(deprecated)*
- [`requiredKeys(forLanguage:)`](custompronoun/requiredkeys(forlanguage_)~783f07.md) — Returns a collection of the custom pronoun keys required by this language. *(deprecated)*

### Determining Pronoun Forms

- [`subjectForm`](custompronoun/subjectform.md) — The subject pronoun form to apply when using this custom pronoun behavior. *(deprecated)*
- [`objectForm`](custompronoun/objectform.md) — The object pronoun form to apply when using this custom pronoun behavior. *(deprecated)*
- [`possessiveForm`](custompronoun/possessiveform.md) — The posessive pronoun form to apply when using this custom pronoun behavior. *(deprecated)*
- [`possessiveAdjectiveForm`](custompronoun/possessiveadjectiveform.md) — The posessive adjective pronoun form to apply when using this custom pronoun behavior. *(deprecated)*
- [`reflexiveForm`](custompronoun/reflexiveform.md) — The reflexive pronoun form to apply when using this custom pronoun behavior. *(deprecated)*

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing Per-Language Features

- [`setCustomPronoun(_:forLanguage:)`](setcustompronoun(__forlanguage_)~21a806.md) — Sets a custom pronoun behavior for this morphology to apply to the given language. *(deprecated)*
- [`customPronoun(forLanguage:)`](custompronoun(forlanguage_)~707f4f.md) — Returns any custom pronoun behavior this morphology applies to the given language. *(deprecated)*
