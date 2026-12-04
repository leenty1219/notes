---
title: "NSMorphologyCustomPronoun"
path: /documentation/foundation/nsmorphologycustompronoun
url: https://developer.apple.com/documentation/foundation/nsmorphologycustompronoun
kind: class
module: Foundation
platforms: "iOS 15.0+ (deprecated 17.0), iPadOS 15.0+ (deprecated 17.0), Mac Catalyst 15.0+ (deprecated 17.0), macOS 12.0+ (deprecated 14.0), tvOS 15.0+ (deprecated 17.0), visionOS 1.0+ (deprecated 1.0), watchOS 8.0+ (deprecated 10.0)"
---

# NSMorphologyCustomPronoun

*Class*

A custom pronoun behavior for use in a specific langauge.

**Availability:** iOS 15.0+ (deprecated 17.0), iPadOS 15.0+ (deprecated 17.0), Mac Catalyst 15.0+ (deprecated 17.0), macOS 12.0+ (deprecated 14.0), tvOS 15.0+ (deprecated 17.0), visionOS 1.0+ (deprecated 1.0), watchOS 8.0+ (deprecated 10.0)

```occ
@interface NSMorphologyCustomPronoun : NSObject
```

## Overview

Set a [`NSMorphologyCustomPronoun`](nsmorphologycustompronoun.md) instance on a [`NSMorphology`](nsmorphology.md) instance when you want to provide a langauge-specific customization of pronoun use in that language. Different languages have different requirements for the grammatical information needed to apply a custom pronoun, so you set custom pronoun behavior on a per-language basis.

The example below shows how to create English “ze” and “hir” custom pronouns:

```objc
let ze = [[NSMorphologyCustomPronoun alloc] init];
ze.subjectForm = "ze";
ze.objectForm = "hir";
ze.possessiveForm = "hir";
ze.possessiveAdjectiveForm = "hir";
ze.reflexiveForm = "hirself";
```

[`NSMorphologyCustomPronoun`](nsmorphologycustompronoun.md) only supports third-person pronouns. Use this feature when your app needs to refer to third parties with a specific pronoun.

## Topics

### Assessing Custom Pronoun Support

- [`isSupportedForLanguage:`](nsmorphologycustompronoun/issupportedforlanguage_~d5dbb4.md) — Returns a Boolean value that indicates whether the given language supports setting custom pronouns. *(deprecated)*
- [`requiredKeysForLanguage:`](nsmorphologycustompronoun/requiredkeysforlanguage_~065fc9.md) — Returns a collection of the custom pronoun keys required by this language. *(deprecated)*

### Determining Pronoun Forms

- [`subjectForm`](nsmorphologycustompronoun/subjectform.md) — The subject pronoun form to apply when using this custom pronoun behavior. *(deprecated)*
- [`objectForm`](nsmorphologycustompronoun/objectform.md) — The object pronoun form to apply when using this custom pronoun behavior. *(deprecated)*
- [`possessiveForm`](nsmorphologycustompronoun/possessiveform.md) — The posessive pronoun form to apply when using this custom pronoun behavior. *(deprecated)*
- [`possessiveAdjectiveForm`](nsmorphologycustompronoun/possessiveadjectiveform.md) — The posessive adjective pronoun form to apply when using this custom pronoun behavior. *(deprecated)*
- [`reflexiveForm`](nsmorphologycustompronoun/reflexiveform.md) — The reflexive pronoun form to apply when using this custom pronoun behavior. *(deprecated)*

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Accessing Per-Language Features

- [`setCustomPronoun:forLanguage:error:`](nsmorphology/setcustompronoun_forlanguage_error_~0afb43.md) — Sets a custom pronoun behavior for this morphology to apply to the given language. *(deprecated)*
- [`customPronounForLanguage:`](nsmorphology/custompronounforlanguage_~e98960.md) — Returns any custom pronoun behavior this morphology applies to the given language. *(deprecated)*
