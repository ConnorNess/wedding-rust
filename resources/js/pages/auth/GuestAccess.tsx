import { Form, Link } from '@inertiajs/react';
import { useAccessFragment } from '../../components/use-access-fragment';

export default function GuestAccess() {
    const [code, setCode] = useAccessFragment();
    return (
        <main className="min-h-screen bg-zinc-50 px-6 py-16 text-zinc-900">
            <div className="mx-auto max-w-md">
                <h1 className="text-3xl font-semibold">Welcome</h1>
                <p className="mt-3 text-zinc-600">Use your personal guest access to view the wedding website.</p>
                <Form action="/access" method="post" className="mt-8 flex flex-col gap-5">
                    {({ errors, processing }) => (
                        <>
                            <label className="flex flex-col gap-2">
                                Guest access code
                                <input
                                    name="code"
                                    value={code}
                                    onChange={(event) => setCode(event.target.value)}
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
                                Continue to the wedding website
                            </button>
                        </>
                    )}
                </Form>
                <Link href="/login" className="mt-6 inline-block text-sm underline">
                    Account sign-in
                </Link>
            </div>
        </main>
    );
}
