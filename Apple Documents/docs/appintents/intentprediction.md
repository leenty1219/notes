---
title: "IntentPrediction"
path: /documentation/appintents/intentprediction
url: https://developer.apple.com/documentation/appintents/intentprediction
kind: struct
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# IntentPrediction

*Structure*

A prediction for an app intent that the system might display to someone when it’s relevant.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct IntentPrediction<Intent, T> where Intent : AppIntent
```

## Overview

Use the `IntentPrediction` type to provide a description of your app intent that the system can use when offering proactive suggestions. You create this type from the [`predictionConfiguration`](predictableintent/predictionconfiguration.md) property of your app intent. Use the type to provide a [`DisplayRepresentation`](displayrepresentation.md) structure with a suitable description of your app intent’s purpose.

The following example shows an implementation of the [`predictionConfiguration`](predictableintent/predictionconfiguration.md) property that creates an `IntentPrediction` type. During creation of the type, the code passes the app intent’s `name` property to the `IntentPrediction` initializer, and maps it to the `name` parameter in the closure. The description incorporates this value in the text it provides.

```swift
struct CreateBook: AppIntent, PredictableIntent {
    @Parameter(title: "Book Name")
    var name: String?

    @Parameter(title: "Author", query: AuthorQuery.self)
    var author: AuthorEntity?

    static var predictionConfiguration: some IntentPredictionConfiguration {
        IntentPrediction(parameters: (\Self.$name)) { name in
            DisplayRepresentation(
                title: "Create a book named \(name)"
            )
        }
    }

    @MainActor
    func perform() async throws -> IntentResult<BookEntity> {
        ...
    }
}
```

## Topics

### Creating a prediction

- [`init(displayRepresentation:)`](intentprediction/init(displayrepresentation_)~5c85fa.md)
- [`init(parameters:displayRepresentation:)`](intentprediction/init(parameters_displayrepresentation_)-1zdkp~092a73.md)
- [`init(parameters:displayRepresentation:)`](intentprediction/init(parameters_displayrepresentation_)-2ct6i~294c18.md)
- [`init(parameters:displayRepresentation:)`](intentprediction/init(parameters_displayrepresentation_)-2lf5t~894a7e.md)
- [`init(parameters:displayRepresentation:)`](intentprediction/init(parameters_displayrepresentation_)-2lf5t~894a7e.md)
- [`init(parameters:displayRepresentation:)`](intentprediction/init(parameters_displayrepresentation_)-39wfu~de544b.md)
- [`init(parameters:displayRepresentation:)`](intentprediction/init(parameters_displayrepresentation_)-3wlt7~9f1d15.md)
- [`init(parameters:displayRepresentation:)`](intentprediction/init(parameters_displayrepresentation_)-5f3e3~60f923.md)
- [`init(parameters:displayRepresentation:)`](intentprediction/init(parameters_displayrepresentation_)-620xt~fdc667.md)
- [`init(parameters:displayRepresentation:)`](intentprediction/init(parameters_displayrepresentation_)-6i80a~84d7a5.md)
- [`init(parameters:displayRepresentation:)`](intentprediction/init(parameters_displayrepresentation_)-781f1~b7191e.md)
- [`init(parameters:displayRepresentation:)`](intentprediction/init(parameters_displayrepresentation_)-8b851~8725f4.md)
- [`init(parameters:displayRepresentation:)`](intentprediction/init(parameters_displayrepresentation_)-9ibp3~62cbbd.md)
- [`init(parameters:displayRepresentation:)`](intentprediction/init(parameters_displayrepresentation_)-alik~a642e3.md)

### Initializers

- [`init(parameters:displayRepresentation:)`](intentprediction/init(parameters_displayrepresentation_)-1uup3~7e235e.md)
- [`init(parameters:displayRepresentation:)`](intentprediction/init(parameters_displayrepresentation_)-n8dp~68625c.md)
- [`init(parameters:displayRepresentation:)`](intentprediction/init(parameters_displayrepresentation_)-te8o~ce79fe.md)

## Relationships

### Conforms To

- [`IntentPredictionConfiguration`](intentpredictionconfiguration.md) — An interface that provides the configuration for a single prediction.

## See Also

### Add-on behaviors

- [`UndoableIntent`](undoableintent.md) — An interface you use to register undoable actions in your app intent code.
- [`CancellableIntent`](cancellableintent.md) — An interface to support the graceful cancellation of your app intent’s task.
- [`LongRunningIntent`](longrunningintent.md) — An interface you use to extend the background execution time of an app intent that performs a long-running task.
- [`PredictableIntent`](predictableintent.md) — An interface that indicates the system can suggest the intent as a potential action to run.
