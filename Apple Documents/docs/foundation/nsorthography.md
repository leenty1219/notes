---
title: "NSOrthography"
path: /documentation/foundation/nsorthography
url: https://developer.apple.com/documentation/foundation/nsorthography
kind: class
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSOrthography

*Class*

A description of the linguistic content of natural language text, typically used for spelling and grammar checking.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSOrthography
```

## Overview

Use [`NSOrthography`](nsorthography.md) objects to describe the linguistic content of a piece of text, including which scripts the text contains, a dominant language (and possibly other languages) for each script, and a dominant script and language for the text as a whole.

Scripts are uniformly described by four-letter ISO 15924 script codes, such as `"Latn"`, `"Grek"`, and `"Cyrl"`. The supertags `"Jpan"` and `"Kore"` are typically used for Japanese and Korean text, and `"Hans"` and `"Hant"` are typically used for Chinese text. The tag `"Zyyy"` is used if a specific script cannot be identified. See [Internationalization and Localization Guide](https://developer.apple.com/library/archive/documentation/MacOSX/Conceptual/BPInternational/Introduction/Introduction.html#//apple_ref/doc/uid/10000171i) for more information.

Languages are uniformly described by BCP-47 tags (preferably in canonical form). The tag `"und"` is used if a specific language cannot be determined.

You typically work with orthography objects returned from methods and properties for classes like [`NSLinguisticTagger`](nslinguistictagger.md) and [`NSSpellChecker`](../appkit/nsspellchecker.md).

### Subclassing Notes

Subclasses must override the [`dominantScript`](nsorthography/dominantscript.md) and [`languageMap`](nsorthography/languagemap.md) properties. These properties are set using [`init(dominantScript:languageMap:)`](nsorthography/init(dominantscript_languagemap_)~cd3bf3.md) or [`orthographyWithDominantScript:languageMap:`](nsorthography/orthographywithdominantscript_languagemap_~bf18a0.md) in Objective-C.

## Topics

### Creating Orthography Objects

- [`defaultOrthography(forLanguage:)`](nsorthography/defaultorthography(forlanguage_)~f161a8.md) — Creates and returns an orthography object with the default language map for the specified language.
- [`init(dominantScript:languageMap:)`](nsorthography/init(dominantscript_languagemap_)~cd3bf3.md) — Creates an orthography object with the specified dominant script and language map.

### Determining Correspondences Between Languages and Scripts

- [`languageMap`](nsorthography/languagemap.md) — A dictionary that maps script tags to arrays of language tags.
- [`dominantLanguage`](nsorthography/dominantlanguage.md) — The first language in the list of languages for the dominant script.
- [`dominantScript`](nsorthography/dominantscript.md) — The dominant script for the text.
- [`dominantLanguage(forScript:)`](nsorthography/dominantlanguage(forscript_)~ba863f.md) — Returns the dominant language for the specified script.
- [`languages(forScript:)`](nsorthography/languages(forscript_)~f69f3b.md) — Returns the list of languages for the specified script.
- [`allScripts`](nsorthography/allscripts.md) — The scripts appearing as keys in the language map.
- [`allLanguages`](nsorthography/alllanguages.md) — The languages appearing in values of the language map.

### Initializers

- [`init(coder:)`](nsorthography/init(coder_)~4dd5ba.md)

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

### Localization

- [`Locale`](locale.md) — Information about linguistic, cultural, and technological conventions for use in formatting data for presentation.
- [`NSLocalizedString(_:tableName:bundle:value:comment:)`](nslocalizedstring(__tablename_bundle_value_comment_)~a138db.md) — Returns a localized string from a table that Xcode generates for you when exporting localizations.
- [`LocalizedStringResource`](localizedstringresource.md) — A reference to a localizable string, accessible from another process.
- [`CustomLocalizedStringResourceConvertible`](customlocalizedstringresourceconvertible.md) — A type that provides an out-of-process localizable description.
- [`URLResource`](urlresource.md) — A resource located at a particular file URL within a bundle.
