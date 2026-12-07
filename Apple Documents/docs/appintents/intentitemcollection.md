---
title: "IntentItemCollection"
path: /documentation/appintents/intentitemcollection
url: https://developer.apple.com/documentation/appintents/intentitemcollection
kind: struct
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# IntentItemCollection

*Structure*

Return this object to provide an advanced list of options, optionally divided in sections.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct IntentItemCollection<Result> where Result : _IntentValue
```

## Example

```swift
struct CreateBookIntent: AppIntent {
    @Parameter(title: "Author Name", optionsProvider: AuthorNamesOptionsProvider())
    var authorName: String

    struct AuthorNamesOptionsProvider: DynamicOptionsProvider {
        func results() async throws -> ItemCollection<Int> {
            ItemCollection {
                ItemSection("Italian Authors") {
                    "Dante Alighieri"
                    "Alessandro Manzoni"
                }
                ItemSection("Russian Authors") {
                    "Anton Chekhov"
                    "Fyodor Dostoevsky"
                }
            }
        }
    }
}
```

## Topics

### Initializers

- [`init(promptLabel:usesIndexedCollation:items:)`](intentitemcollection/init(promptlabel_usesindexedcollation_items_)~318165.md) — Create a `ItemCollection` containing `Items`, or one or more `Sections`.
- [`init(promptLabel:usesIndexedCollation:sections:)`](intentitemcollection/init(promptlabel_usesindexedcollation_sections_)~71e8e7.md) — Create an `ItemCollection` containing one or more `Sections`.
- [`init(promptLabel:usesIndexedCollation:sectionsBuilder:)`](intentitemcollection/init(promptlabel_usesindexedcollation_sectionsbuilder_)~decd5b.md) — Create an `ItemCollection` containing `Items`, or one or more `Sections` provided by a builder.

### Instance Properties

- [`items`](intentitemcollection/items.md) — Returns all results as an array.
- [`sections`](intentitemcollection/sections.md)

### Type Properties

- [`empty`](intentitemcollection/empty.md) — Returns an empty result.

## Relationships

### Conforms To

- [`ResultsCollection`](resultscollection.md) — A protocol representing a collection of returned items with support for sectioning.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Items and collections

- [`IntentItem`](intentitem.md) — A type describing a value returned from a dynamic options provider, plus information about how to display it to users.
- [`IntentItemSection`](intentitemsection.md) — An object you use to divide dynamic options into sections.
- [`IntentCollectionSize`](intentcollectionsize.md)
- [`IntentResponseStream`](intentresponsestream.md)
