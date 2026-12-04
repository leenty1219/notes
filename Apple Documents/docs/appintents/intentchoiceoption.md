---
title: "IntentChoiceOption"
path: /documentation/appintents/intentchoiceoption
url: https://developer.apple.com/documentation/appintents/intentchoiceoption
kind: struct
module: App Intents
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# IntentChoiceOption

*Structure*

A structure representing an entry in a list of options for a person to choose from before an app intent resumes its action.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct IntentChoiceOption
```

## Overview

Each option includes display text and an optional style that influences its visual presentation. For example, an option for deleting a file might use a text and style to communicate its destructive action.

## Topics

### Structures

- [`IntentChoiceOption.Style`](intentchoiceoption/style-swift.struct.md) — Defines the visual style and semantic meaning of an [`IntentChoiceOption`](intentchoiceoption.md).

### Initializers

- [`init(title:style:)`](intentchoiceoption/init(title_style_)~23ddcd.md) — Creates a new option for a person to choose to continue an app intent.

### Instance Properties

- [`style`](intentchoiceoption/style-swift.property.md) — The style applied to the option, affecting its visual appearance in the system UI.
- [`title`](intentchoiceoption/title.md) — The localized text displayed for this option.

### Type Properties

- [`cancel`](intentchoiceoption/cancel.md) — A system-provided option that cancel the app intent.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.

## See Also

### Disambiguation

- [`ConfirmationConditions`](confirmationconditions.md) — Conditions for a confirmation request.
