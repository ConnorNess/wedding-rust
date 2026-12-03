import { Form, Link } from '@inertiajs/react';
import { useAccessFragment } from '../../components/use-access-fragment';

export default function Activate() {
    const [token] = useAccessFragment();
    return (
        <main className="min-h-screen bg-zinc-50 px-6 py-16 text-zinc-900">
            <div className="mx-auto max-w-md">
                <h1 className="text-3xl font-semibold">Set up your account</h1>
                <p className="mt-3 text-zinc-600">
                    Choose your own sign-in details. Setup links work once and expire after seven days.
                </p>
                {!token && (
                    <p role="status" className="mt-4 text-sm text-zinc-600">
                        Open the setup link shared by a wedding organiser to continue.
                    </p>
                )}
                <Form
                    action="/activate"
                    method="post"
                    resetOnSuccess={['password', 'password_confirmation']}
                    className="mt-8 flex flex-col gap-5"
                >
                    {({ errors, processing }) => (
                        <>
                            <input type="hidden" name="token" value={token} />
                            {errors.token && (
                                <p role="alert" className="text-sm text-red-700">
                                    {errors.token}
                                </p>
                            )}
                            <label className="flex flex-col gap-2">
                                Username
                                <input
                                    name="username"
                                    required
                                    minLength={3}
                                    maxLength={40}
                                    pattern="[A-Za-z0-9._\-]+"
                                    autoComplete="username"
                                    className="rounded-lg border border-zinc-300 bg-white p-3"
                                    aria-describedby="username-hint username-error"
                                />
                                <span id="username-hint" className="text-sm text-zinc-600">
                                    3–40 letters, numbers, dots, underscores or hyphens.
                                </span>
                                {errors.username && (
                                    <span id="username-error" role="alert" className="text-sm text-red-700">
                                        {errors.username}
                                    </span>
                                )}
                            </label>
                            {['password', 'password_confirmation'].map((name) => (
                                <label key={name} className="flex flex-col gap-2">
                                    {name === 'password' ? 'Password' : 'Confirm password'}
                                    <input
                                        name={name}
                                        type="password"
                                        autoComplete="new-password"
                                        minLength={6}
                                        required
                                        className="rounded-lg border border-zinc-300 bg-white p-3"
                                        aria-describedby={`${name}-error`}
                                    />
                                    {errors[name] && (
                                        <span id={`${name}-error`} role="alert" className="text-sm text-red-700">
                                            {errors[name]}
                                        </span>
                                    )}
                                </label>
                            ))}
                            <p className="text-sm text-zinc-600">Use at least 6 characters, up to 72 bytes.</p>
                            <button
                                disabled={processing || !token}
                                className="rounded-lg bg-zinc-900 p-3 text-white disabled:opacity-50"
                            >
                                Set up account and sign in
                            </button>
                        </>
                    )}
                </Form>
                <Link href="/login" className="mt-6 inline-block text-sm underline">
                    Back to sign-in
                </Link>
            </div>
        </main>
    );
}
