---
title: "AppIntent"
path: /documentation/appintents/appintent
url: https://developer.apple.com/documentation/appintents/appintent
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# AppIntent

*Protocol*

An interface you use to express app-specific actions and make them available to the rest of the system.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
protocol AppIntent : PersistentlyIdentifiable, _SupportsAppDependencies, Sendable
```

## Mentioned in

- [Creating your first app intent](creating-your-first-app-intent.md)
- [Responding to the Action button on Apple Watch Ultra](actionbuttonarticle.md)
- [Adding parameters to an app intent](adding-parameters-to-an-app-intent.md)
- [Displaying static and interactive snippets](displaying-static-and-interactive-snippets.md)
- [Getting started with the App Intents framework](getting-started-with-the-app-intents-framework.md)

## Overview

The [`AppIntent`](appintent.md) protocol defines the interface you use to make your app’s actions discoverable by Apple Intelligence and Siri, the Shortcuts app, and other system experiences. This protocol defines the common features that help the system identify your app’s actions and access basic information about them. Implement this protocol in all your app intents, and supplement it with other protocols as needed to support specific types of actions.

Implement this protocol in a new type or existing type in your app, app extension, framework, or Swift package. In your type, use the [`perform()`](appintent/perform().md) method to perform the action and return a result back to the system. If you require input from the person performing the action, add one or more variables to your type and apply the `@Parameter` property wrapper to each. For example, an app intent to start a workout might require the person to specify which workout they want. Before calling your [`perform()`](appintent/perform().md) method, the system resolves any parameters with this wrapper by inferring values from the current conversation or by asking someone explicitly to provide the value. If your app intent requires app-specific data to perform its action, apply the `@Dependency` property wrapper to any variables with that data.

In addition to performing an action, an app intent provides information about the action itself. Implement the [`title`](appintent/title.md) and [`description`](appintent/description.md) properties and set them to localized strings describing your action. If your app intent has parameters, fill in the [`parameterSummary`](appintent/parametersummary.md) property with a description of the action and parameters together. The system uses this information during conversations or when displaying information about your intent.

The following example shows an app intent for ordering an album of music. The intent requires the person to specify the album name at order time. The intent also uses an internal album manager type to locate albums by name and initiate the purchase.

```swift
struct OrderAlbum: AppIntent {
    static var title: LocalizedStringResource { "Order Album" }
    static var description = IntentDescription("Order a vinyl record album.")

    @Parameter(title: "Album", description: "The name of the album to order.")
    var albumName: String

   @Dependency
    private var albumManager: AlbumDataManager

    func perform() async throws -> some IntentResult {
        // Perform the action...
        return .result()
    }

    static var parameterSummary: some ParameterSummary {
        Summary("Order \(\.$albumName)")
    }
}
```

In addition to this protocol, you can define intents that support common actions. System-defined schemas define the requirements needed to support common actions, including the app intent protocol your type needs to adopt and any parameters it needs to define. For example, the [`openAlbum`](assistantschemas/photosintent/openalbum.md) intent requires conformance to the [`OpenIntent`](openintent.md) protocol and a property with an [`AppEntity`](appentity.md) type for the photo album. For information about the available schemas, see [App schema domains](app-schema-domains.md).

For additional app intent protocols you can adopt in your app, see [App intent types](app-intent-types.md). For information on how to create an app intent, see [Creating your first app intent](creating-your-first-app-intent.md).

## Topics

### Creating an app intent

- [`init()`](appintent/init().md) — Creates and returns the app intent.

### Specifying the authentication policy

- [`authenticationPolicy`](appintent/authenticationpolicy.md) — The authentication policy to enforce when running the app intent.
- [`IntentAuthenticationPolicy`](intentauthenticationpolicy.md) — The authentication policies you can apply to an app intent when it runs.

### Specifying the intent’s allowed target

- [`allowedExecutionTargets`](appintent/allowedexecutiontargets.md) — The list of targets this intent can be executed against.
- [`IntentExecutionTargets`](intentexecutiontargets.md) — A set of options that describes which process performs an intent or entity query.
- [`AppIntent.ExecutionTargets`](appintent/executiontargets.md)

### Configuring the metadata

- [`title`](appintent/title.md) — A short, localized, human-readable string that conveys the app intent’s action.
- [`description`](appintent/description.md) — A localized string that describes what the app intent does.
- [`isDiscoverable`](appintent/isdiscoverable.md) — A Boolean value that indicates whether system features can discover this app intent.

### Performing the action

- [`perform()`](appintent/perform().md) — Performs the intent’s action and returns a result, after resolving any parameters.
- [`systemContext`](appintent/systemcontext.md) — Contextual information that the system provides while it performs the app intent.
- [`PerformResult`](appintent/performresult.md)

### Running in the foreground or background

- [`supportedModes`](appintent/supportedmodes.md) — The foreground and background modes the app intent supports.
- [`IntentModes`](intentmodes.md) — A set of options you use to configure the runtime behavior of an app intent.
- [`continueInForeground(_:alwaysConfirm:)`](appintent/continueinforeground(__alwaysconfirm_)~3ba6eb.md) — Attempts to transition the app to the foreground after optionally requesting permission to do so.
- [`needsToContinueInForegroundError(_:alwaysConfirm:)`](appintent/needstocontinueinforegrounderror(__alwaysconfirm_)~63a827.md) — Asks the person to continue the intent’s action in the foreground.

### Requesting more information

- [`requestChoice(between:dialog:)`](appintent/requestchoice(between_dialog_)~7d69dc.md) — Pauses the app intent and asks the person to choose an option from the specified list.
- [`requestChoice(between:dialog:content:)`](appintent/requestchoice(between_dialog_content_)~c80b8c.md) — Pauses the app intent, asks the person to choose from the specified options, and provides additional content related to those options.
- [`requestChoice(between:dialog:view:)`](appintent/requestchoice(between_dialog_view_)~e14b91.md) — Pauses the app intent, asks the person to choose from the specified options, and provides a view with additional data.

### Requesting confirmation

- [`requestConfirmation()`](appintent/requestconfirmation().md) — Displays a prompt that asks the person for confirmation before performing the app intent.
- [`requestConfirmation(conditions:actionName:dialog:)`](appintent/requestconfirmation(conditions_actionname_dialog_)~d3de4e.md) — Displays a confirmation prompt that includes the specified text and action details.
- [`requestConfirmation(conditions:actionName:dialog:showDialogAsPrompt:content:)`](appintent/requestconfirmation(conditions_actionname_dialog_showdialogasprompt_content_)~d0ea66.md) — Displays a confirmation prompt with an interactive snippet.
- [`requestConfirmation(conditions:actionName:dialog:showDialogAsPrompt:snippetIntent:)`](appintent/requestconfirmation(conditions_actionname_dialog_showdialogasprompt_snippetintent_)-3vewj~ee8378.md) — Displays a confirmation prompt that includes an interactive snippet.
- [`requestConfirmation(conditions:actionName:dialog:showDialogAsPrompt:snippetIntent:)`](appintent/requestconfirmation(conditions_actionname_dialog_showdialogasprompt_snippetintent_)-jxb8~635427.md) — Displays a confirmation prompt with an interactive snippet.

### Donating the intent to the system

- [`donate()`](appintent/donate()-1e60c.md) — Donates the app intent to the system asynchronously.
- [`donate()`](appintent/donate()-jp6k.md) — Donates the app intent to the system.
- [`donate(result:)`](appintent/donate(result_)-36cia~5bd482.md) — Donates the app intent and a result to the system asynchronously.
- [`donate(result:)`](appintent/donate(result_)-9b25i~61053d.md) — Donates the app intent and a result to the system asynchronously.
- [`callAsFunction(donate:)`](appintent/callasfunction(donate_)-3qvbt~5b635e.md) — Runs the intent’s action after resolving any parameters, returns the resulting value, and optionally donates the intent to the system.
- [`callAsFunction(donate:)`](appintent/callasfunction(donate_)-7v1om~10b24a.md) — Runs the intent’s action after resolving any parameters, and optionally donates the intent to the system.

### Summarizing the parameters

- [`SummaryContent`](appintent/summarycontent.md) — The type of parameter summary representing this intent.
- [`parameterSummary`](appintent/parametersummary.md) — The parameter summary the Shortcuts app uses to generate shortcuts for this intent.
- [`parameterSummary`](appintent/parametersummary-4vgic.md)
- [`ParameterSummaryBuilder`](parametersummarybuilder.md) — A result builder that allows you to declaratively describe a parameter summary.
- [`AppIntent.Parameter`](appintent/parameter.md)
- [`AppIntent.Case`](appintent/case.md)
- [`AppIntent.DefaultCase`](appintent/defaultcase.md)
- [`AppIntent.Summary`](appintent/summary.md)
- [`AppIntent.Switch`](appintent/switch.md)
- [`AppIntent.When`](appintent/when.md)
- [`AppIntent.Option`](appintent/option.md) — A convenience type alias that represents a choice option within the scope of an app intent.

### Deprecated

- [`openAppWhenRun`](appintent/openappwhenrun.md) — A Boolean property that tells the system to consider the app intent even if its app is not in the foreground. *(deprecated)*
- [`requestConfirmation(result:confirmationActionName:showPrompt:)`](appintent/requestconfirmation(result_confirmationactionname_showprompt_)~1319a5.md) — Requests user confirmation before performing the app intent. *(deprecated)*
- [`requestConfirmation(output:confirmationActionName:showPrompt:)`](appintent/requestconfirmation(output_confirmationactionname_showprompt_)~a64d47.md) *(deprecated)*

## Relationships

### Inherits From

- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Inherited By

- [`AssistantIntent`](assistantintent.md) — An app intent that Siri performs to fulfill a person’s request.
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
- [`ForegroundContinuableIntent`](foregroundcontinuableintent.md) — A protocol you use for app intents which begin their work with the app in the background but may request to continue in the foreground. *(deprecated)*
- [`LiveActivityIntent`](liveactivityintent.md) — An intent that starts, pauses, or otherwise modifies a Live Activity when it runs.
- [`LiveActivityStartingIntent`](liveactivitystartingintent.md) — An intent that starts, pauses, or otherwise modifies a Live Activity. *(deprecated)*
- [`LongRunningIntent`](longrunningintent.md) — An interface you use to extend the background execution time of an app intent that performs a long-running task.
- [`OpenIntent`](openintent.md) — An app intent that opens and displays a specific item in your app’s interface.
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
- [`SystemIntent`](systemintent.md) — Designates intent types provided by App Intents.
- [`TargetContentProvidingIntent`](targetcontentprovidingintent.md) — An interface that provides a custom content identifier for an app intent.
- [`UISceneAppIntent`](uisceneappintent.md) — An interface you use to direct an app intent to a specific scene in your UIKit app.
- [`URLRepresentableIntent`](urlrepresentableintent.md) — An interface you add to an app intent type so the system can handle it like a universal link.
- [`UndoableIntent`](undoableintent.md) — An interface you use to register undoable actions in your app intent code.
- [`WidgetConfigurationIntent`](widgetconfigurationintent.md) — An interface for configuring a WidgetKit widget.

### Conforming Types

- [`EmptySnippetIntent`](emptysnippetintent.md) — A snippet intent that renders an empty view.
- [`OpenURLIntent`](openurlintent.md) — An app intent that opens one of your universal links and displays its contents.
- [`RunSystemShortcutIntent`](runsystemshortcutintent.md) — An app intent you use in widgets to open another app or perform an App Shortcut, custom shortcut, or system action.

## See Also

### App intent definition

- [Creating your first app intent](creating-your-first-app-intent.md) — Create your first app intent that makes your app available in system experiences like Spotlight or the Shortcuts app.
- [Configuring the runtime behavior of your app intents](configuring-the-runtime-behavior-of-your-app-intents.md) — Configure your app intents to run from your app in the foreground or background, or from an app extension in the background.
- [Accelerating app interactions with App Intents](acceleratingappinteractionswithappintents.md) — Enable people to use your app’s features quickly through Siri, Spotlight, and Shortcuts.
- [Soup Chef with App Intents: Migrating custom intents](../sirikit/soup-chef-with-app-intents-migrating-custom-intents.md) — Integrating App Intents to provide your appʼs actions to Siri and Shortcuts.
- [App intent types](app-intent-types.md) — Build your intents from types that define common behaviors such as opening or deleting items, playing or recording media, and more.
