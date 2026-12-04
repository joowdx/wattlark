<!DOCTYPE html>
<html lang="en">
    <head>
        <meta charset="utf-8">
        <meta name="viewport" content="width=device-width, initial-scale=1">
        <meta name="color-scheme" content="light dark">
        {{-- The style nonce of this response, for Radix and Inertia's progress bar (research R19). --}}
        <meta name="csp-nonce" content="{{ Vite::cspNonce() }}">
        <link rel="icon" href="/favicon.ico" sizes="any">

        @viteReactRefresh
        @vite(['resources/js/app.tsx', "resources/js/pages/{$page['component']}.tsx"])
        <x-inertia::head>
            <title>Wattlark</title>
        </x-inertia::head>
    </head>
    <body class="font-sans antialiased">
        <x-inertia::app />
    </body>
</html>
