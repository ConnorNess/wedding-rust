import { Form } from '@inertiajs/react';

export default function Login() {
    return (
        <main className="min-h-screen bg-zinc-50 px-6 py-16 text-zinc-900">
            <div className="mx-auto max-w-md">
                <h1 className="text-3xl font-semibold">Welcome</h1>
                <p className="mt-3 text-zinc-600">Sign in to view the wedding website.</p>
                <Form action="/access" method="post" className="mt-8 flex flex-col gap-3">
                    {({ errors, processing }) => (
                        <>
                            <label className="flex flex-col gap-2">
                                Guest access code
                                <input
                                    name="code"
                                    autoComplete="off"
                                    required
                                    maxLength={72}
                                    className="rounded-lg border border-zinc-300 bg-white p-3 font-mono"
                                    aria-describedby="code-error"
                                />
                            </label>
                            {errors.code && (
                                <p id="code-error" role="alert" className="text-sm text-red-700">
                                    {errors.code}
                                </p>
                            )}
                            <button
                                disabled={processing}
                                className="rounded-lg bg-zinc-900 p-3 text-white disabled:opacity-50"
                            >
                                Continue as guest
                            </button>
                        </>
                    )}
                </Form>
                <h2 className="mt-10 text-xl font-semibold">Account sign-in</h2>
                <Form action="/login" method="post" resetOnSuccess={['password']} className="mt-8 flex flex-col gap-5">
                    {({ errors, processing }) => (
                        <>
                            <label className="flex flex-col gap-2">
                                Username
                                <input
                                    name="username"
                                    type="text"
                                    autoComplete="username"
                                    required
                                    maxLength={40}
                                    className="rounded-lg border border-zinc-300 bg-white p-3"
                                    aria-invalid={!!errors.username}
                                    aria-describedby={errors.username ? 'username-error' : undefined}
                                />
                                {errors.username && (
                                    <span id="username-error" role="alert" className="text-sm text-red-700">
                                        {errors.username}
                                    </span>
                                )}
                            </label>
                            <label className="flex flex-col gap-2">
                                Password
                                <input
                                    name="password"
                                    type="password"
                                    autoComplete="current-password"
                                    required
                                    className="rounded-lg border border-zinc-300 bg-white p-3"
                                    aria-invalid={!!errors.password}
                                    aria-describedby={errors.password ? 'password-error' : undefined}
                                />
                                {errors.password && (
                                    <span id="password-error" role="alert" className="text-sm text-red-700">
                                        {errors.password}
                                    </span>
                                )}
                            </label>
                            <button
                                disabled={processing}
                                className="rounded-lg bg-zinc-900 px-4 py-3 font-medium text-white disabled:opacity-50"
                            >
                                {processing ? 'Signing in…' : 'Sign in'}
                            </button>
                        </>
                    )}
                </Form>
            </div>
        </main>
    );
}
