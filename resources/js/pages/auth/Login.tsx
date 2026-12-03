import { Form, Link } from '@inertiajs/react';

export default function Login() {
    return (
        <main className="min-h-screen bg-zinc-50 px-6 py-16 text-zinc-900">
            <div className="mx-auto max-w-md">
                <Link href="/" className="text-sm underline">
                    Back to home
                </Link>
                <h1 className="mt-8 text-3xl font-semibold">Sign in</h1>
                <p className="mt-3 text-zinc-600">Use the account details provided by the site administrator.</p>
                <Form action="/login" method="post" resetOnSuccess={['password']} className="mt-8 flex flex-col gap-5">
                    {({ errors, processing }) => (
                        <>
                            <label className="flex flex-col gap-2">
                                Email address
                                <input
                                    name="email"
                                    type="email"
                                    autoComplete="username"
                                    required
                                    maxLength={255}
                                    className="rounded-lg border border-zinc-300 bg-white p-3"
                                    aria-invalid={!!errors.email}
                                    aria-describedby={errors.email ? 'email-error' : undefined}
                                />
                                {errors.email && (
                                    <span id="email-error" role="alert" className="text-sm text-red-700">
                                        {errors.email}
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
