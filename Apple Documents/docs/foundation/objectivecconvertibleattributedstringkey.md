---
title: "ObjectiveCConvertibleAttributedStringKey"
path: /documentation/foundation/objectivecconvertibleattributedstringkey
url: https://developer.apple.com/documentation/foundation/objectivecconvertibleattributedstringkey
kind: protocol
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# ObjectiveCConvertibleAttributedStringKey

*Protocol*

A protocol that defines Objective-C interoperability with an attribute key’s value type.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
protocol ObjectiveCConvertibleAttributedStringKey : AttributedStringKey
```

## Overview

Conform to this protocol to allow your attributed string key to customize its Objective-C conversion behavior. This allows you to define an Objective-C value type and provide methods to convert to and from this type.

Attributed string keys that don’t conform to this protocol cast the value to [`AnyObject`](../swift/anyobject.md) before converting to Objective-C. When converting from Objective-C, the value casts to the key’s [`Value`](attributedstringkey/value.md) type. In cases where Swift types bridge automatically to Objective-C types, like [`String`](../swift/string.md) to [`NSString`](nsstring.md), this default behavior is adequate. But for unbridged value types, you need to conform to this protocol and provide the conversion methods.

## Topics

### Accessing the Objective-C Type

- [`ObjectiveCValue`](objectivecconvertibleattributedstringkey/objectivecvalue.md) — The Objective-C type that corresponds to this key’s value type.

### Converting between Swift and Objective-C Types

- [`objectiveCValue(for:)`](objectivecconvertibleattributedstringkey/objectivecvalue(for_)~f42ca9.md) — Returns an Objective-C typed value for a given value of this key’s type.
- [`value(for:)`](objectivecconvertibleattributedstringkey/value(for_)~458305.md) — Returns a value of this key’s type for a given Objective-C value.

## Relationships

### Inherits From

- [`AttributedStringKey`](attributedstringkey.md) — A type that defines an attribute’s name and type.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`AttributeScopes.AccessibilityAttributes.AdjustedPitchAttribute`](attributescopes/accessibilityattributes/adjustedpitchattribute.md) — An attribute to adjust the pitch the spoken speech.
- [`AttributeScopes.AccessibilityAttributes.AnnouncementPriorityAttribute`](attributescopes/accessibilityattributes/announcementpriorityattribute.md) — An attribute to define the urgency of the announcement.
- [`AttributeScopes.AccessibilityAttributes.HeadingLevelAttribute`](attributescopes/accessibilityattributes/headinglevelattribute.md) — An attribute for the level of this heading.
- [`AttributeScopes.AccessibilityAttributes.TextualContextAttribute`](attributescopes/accessibilityattributes/textualcontextattribute.md) — An attribute for the textual context.
- [`AttributeScopes.AppKitAttributes.AdaptiveImageGlyphAttribute`](attributescopes/appkitattributes/adaptiveimageglyphattribute.md)
- [`AttributeScopes.AppKitAttributes.StrikethroughStyleAttribute`](attributescopes/appkitattributes/strikethroughstyleattribute.md)
- [`AttributeScopes.AppKitAttributes.UnderlineStyleAttribute`](attributescopes/appkitattributes/underlinestyleattribute.md)
- [`AttributeScopes.FoundationAttributes.InflectionAlternativeAttribute`](attributescopes/foundationattributes/inflectionalternativeattribute.md) — An attribute that provides an alternative inflection phrase when the system can’t achieve grammatical agreement.
- [`AttributeScopes.FoundationAttributes.InlinePresentationIntentAttribute`](attributescopes/foundationattributes/inlinepresentationintentattribute.md) — A type for using an inline presentation intent as an attribute.
- [`AttributeScopes.FoundationAttributes.LinkAttribute`](attributescopes/foundationattributes/linkattribute.md) — A type for using a link as an attribute.
- [`AttributeScopes.FoundationAttributes.ListItemDelimiterAttribute`](attributescopes/foundationattributes/listitemdelimiterattribute.md)
- [`AttributeScopes.FoundationAttributes.PersonNameComponentAttribute`](attributescopes/foundationattributes/personnamecomponentattribute.md) — A type for using a person name component as an attribute.
- [`AttributeScopes.UIKitAttributes.AdaptiveImageGlyphAttribute`](attributescopes/uikitattributes/adaptiveimageglyphattribute.md)
- [`AttributeScopes.UIKitAttributes.StrikethroughStyleAttribute`](attributescopes/uikitattributes/strikethroughstyleattribute.md)
- [`AttributeScopes.UIKitAttributes.UnderlineStyleAttribute`](attributescopes/uikitattributes/underlinestyleattribute.md)
