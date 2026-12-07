---
title: "PersistentlyIdentifiable"
path: /documentation/appintents/persistentlyidentifiable
url: https://developer.apple.com/documentation/appintents/persistentlyidentifiable
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# PersistentlyIdentifiable

*Protocol*

Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
protocol PersistentlyIdentifiable
```

## Topics

### Type Properties

- [`persistentIdentifier`](persistentlyidentifiable/persistentidentifier.md) — A string that uniquely identifies this type.

## Relationships

### Inherited By

- [`AppEntity`](appentity.md) — An interface for making a custom type or app-specific concept discoverable by Apple Intelligence and experiences like Siri or the Shortcuts app.
- [`AppEnum`](appenum.md) — An interface to express that a custom type has a predefined, static set of values.
- [`AppIntent`](appintent.md) — An interface you use to express app-specific actions and make them available to the rest of the system.
- [`AppUnionValueCasesProviding`](appunionvaluecasesproviding.md) — A protocol for the cases enumeration of an `AppUnionValue`.
- [`AppValue`](appvalue.md) — An interface that describes conceptual types you use in app intents.
- [`AssistantEntity`](assistantentity.md) — An app entity that Apple Intelligence can discover to fulfill a person’s request.
- [`AssistantEnum`](assistantenum.md) — A value that Apple Intelligence and Siri use to fulfill a person’s request.
- [`AssistantIntent`](assistantintent.md) — An app intent that Siri performs to fulfill a person’s request.
- [`AssistantSchemaEntity`](assistantschemaentity.md)
- [`AssistantSchemaEnum`](assistantschemaenum.md)
- [`AssistantSchemaIntent`](assistantschemaintent.md)
- [`AudioPlaybackIntent`](audioplaybackintent.md) — An App Intent that plays, pauses, or otherwise modifies audio playback state when it executes.
- [`AudioRecordingIntent`](audiorecordingintent.md) — An app intent that starts, stops or otherwise modifies audio recording state.
- [`AudioStartingIntent`](audiostartingintent.md) — An App Intent that plays, pauses, or otherwise modifies audio playback state when it executes. *(deprecated)*
- [`CameraCaptureIntent`](cameracaptureintent.md) — Designates intent that will launch an activity that uses device’s camera to capture photos or videos. Marking your intent with this protocol makes it available as a possible action for Camera quick action.
- [`CancellableIntent`](cancellableintent.md) — An interface to support the graceful cancellation of your app intent’s task.
- [`ControlConfigurationIntent`](controlconfigurationintent.md) — An interface for configuring a Control Center module.
- [`CustomIntentMigratedAppIntent`](customintentmigratedappintent.md) — An interface for replacing a custom SiriKit intent that allows existing shortcuts and donations to continue working.
- [`DeleteIntent`](deleteintent.md) — Delete the associated entity(s).
- [`DeprecatedAppIntent`](deprecatedappintent.md) — An app intent that marks an action as deprecated and informs people which action to use instead.
- [`EntityPropertyQuery`](entitypropertyquery.md) — An interface for locating entities by matching values against one or more of their properties.
- [`EntityQuery`](entityquery.md) — An interface for locating app entity instances by identifier.
- [`EntityStringQuery`](entitystringquery.md) — An interface that locates entities using arbitrary string input.
- [`EnumerableEntityQuery`](enumerableentityquery.md) — An interface you use to provide a short list of entities that are relatively small in size.
- [`FileEntity`](fileentity.md) — An entity that refers to a document or other file.
- [`ForegroundContinuableIntent`](foregroundcontinuableintent.md) — A protocol you use for app intents which begin their work with the app in the background but may request to continue in the foreground. *(deprecated)*
- [`IndexedEntity`](indexedentity.md) — An interface that allows you to include an entity in your app’s Spotlight index.
- [`IndexedEntityQuery`](indexedentityquery.md) — An interface that adds Spotlight reindexing support to your entity query.
- [`IntentValueQuery`](intentvaluequery.md) — A query that provides entity values to the system; for example, for visual intelligence search.
- [`LiveActivityIntent`](liveactivityintent.md) — An intent that starts, pauses, or otherwise modifies a Live Activity when it runs.
- [`LiveActivityStartingIntent`](liveactivitystartingintent.md) — An intent that starts, pauses, or otherwise modifies a Live Activity. *(deprecated)*
- [`LongRunningIntent`](longrunningintent.md) — An interface you use to extend the background execution time of an app intent that performs a long-running task.
- [`OpenIntent`](openintent.md) — An app intent that opens and displays a specific item in your app’s interface.
- [`OwnershipProvidingEntity`](ownershipprovidingentity.md) — A type that provides the system with ownership and sharing context for an app entity.
- [`PauseWorkoutIntent`](pauseworkoutintent.md) — An App Intent that lets someone pause your app’s current workout session.
- [`PlayVideoIntent`](playvideointent.md) — An intent that looks for videos based on a search term, then plays the content.
- [`PredictableIntent`](predictableintent.md) — An interface that indicates the system can suggest the intent as a potential action to run.
- [`ProgressReportingIntent`](progressreportingintent.md) — An intent that reports progress to the system during its execution
- [`PushToTalkTransmissionIntent`](pushtotalktransmissionintent.md) — An intent that begins or ends an audio transmission with the Push to Talk framework.
- [`ResumeWorkoutIntent`](resumeworkoutintent.md) — An App Intent that lets someone resume your app’s paused workout session.
- [`SetFocusFilterIntent`](setfocusfilterintent.md) — An interface for providing an app intent that you use to adapt your app’s behavior when Focus changes.
- [`SetValueIntent`](setvalueintent.md) — An intent that contains a value which can be set.
- [`ShowInAppSearchResultsIntent`](showinappsearchresultsintent.md) — An app intent that displays a set of search results in the app’s interface.
- [`SnippetIntent`](snippetintent.md) — An app intent that presents an interactive snippet onscreen.
- [`StartDiveIntent`](startdiveintent.md) — An App Intent that lets people start a dive session when they press the Action button on Apple Watch Ultra.
- [`StartWorkoutIntent`](startworkoutintent.md) — An App Intent for starting a workout.
- [`SyncableEntity`](syncableentity.md) — An interface that indicates your entity has an identifier that’s consistent across devices.
- [`SystemIntent`](systemintent.md) — Designates intent types provided by App Intents.
- [`TargetContentProvidingIntent`](targetcontentprovidingintent.md) — An interface that provides a custom content identifier for an app intent.
- [`TransientAppEntity`](transientappentity.md) — A type that represents a transient model object which exposes its interface to App Intents via properties. Note that `TransientAppEntity` types are not meant to be queried.
- [`UISceneAppIntent`](uisceneappintent.md) — An interface you use to direct an app intent to a specific scene in your UIKit app.
- [`URLRepresentableEntity`](urlrepresentableentity.md) — An interface you apply to an app entity type so the system can handle it like a universal link.
- [`URLRepresentableEnum`](urlrepresentableenum.md) — An interface you apply to an app enum type so the system can handle it like a universal link.
- [`URLRepresentableIntent`](urlrepresentableintent.md) — An interface you add to an app intent type so the system can handle it like a universal link.
- [`UndoableIntent`](undoableintent.md) — An interface you use to register undoable actions in your app intent code.
- [`UniqueAppEntity`](uniqueappentity.md) — An AppEntity subtype for entities that only have a single instance.
- [`UniqueAppEntityQuery`](uniqueappentityquery.md) — A query designed for only returning a single possible value, provided by `uniqueEntity`. Protocol extensions will provide the other required query methods based on that.
- [`WidgetConfigurationIntent`](widgetconfigurationintent.md) — An interface for configuring a WidgetKit widget.

### Conforming Types

- [`EmptySnippetIntent`](emptysnippetintent.md) — A snippet intent that renders an empty view.
- [`OpenURLIntent`](openurlintent.md) — An app intent that opens one of your universal links and displays its contents.
- [`RunSystemShortcutIntent`](runsystemshortcutintent.md) — An app intent you use in widgets to open another app or perform an App Shortcut, custom shortcut, or system action.
- [`StringSearchScope`](stringsearchscope.md) — Constants that describe the types of content your app includes in search results when the search criteria is a string.
- [`SystemShortcut`](systemshortcut.md) — An opaque reference to a user-configured action for use in a widget button.
- [`UniqueAppEntityProvider`](uniqueappentityprovider.md) — A simplified query type conforming to `UniqueAppEntityQuery`.  Use this as the value of the `defaultQuery` of an entity conforming to `UniqueAppEntity`.
- [`VideoCategory`](videocategory.md)

## See Also

### Entity identity

- [`EntityIdentifier`](entityidentifier.md) — A type that uniquely identifies a specific instance of an app entity.
- [`EntityIdentifierConvertible`](entityidentifierconvertible.md) — An interface for converting between an entity’s identifier and its string representation.
- [`FileEntityIdentifier`](fileentityidentifier.md) — An identifier for an app entity that refers to a document or other file.
- [`SyncableEntityIdentifier`](syncableentityidentifier.md) — A type-safe wrapper you use to specify different local and stable identifiers for an entity.
- [`AttributedEntityIdentifier`](attributedentityidentifier.md) — A unique identifier for an app entity instance within an application.
- [`AttributedTypeIdentifier`](attributedtypeidentifier.md) — A unique identifier for an app entity or transient app entity type within an application bundle.
- [`AppEntityAnnotatable`](appentityannotatable.md) — An interface that system types adopt and use to manage their relationship to app entities.
