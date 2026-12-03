import { Form } from '@inertiajs/react';

export default function AccessControls({ accountId }: { accountId: number }) {
    return (
        <section className="mt-10 rounded-xl border border-zinc-200 bg-white p-5" aria-label="Manage account access">
            <h2 className="text-xl font-semibold">Account access</h2>
            <p className="mt-2 text-sm text-zinc-600">
                Replacing access creates a new guest or setup link. Revoking access blocks sign-in until a replacement
                is generated. Both actions sign out existing sessions, including your own if this is your account.
            </p>
            <div className="mt-5 grid gap-6 sm:grid-cols-2">
                {(['post', 'delete'] as const).map((method) => (
                    <Form
                        key={method}
                        action={`/users/${accountId}/access`}
                        method={method}
                        className="flex flex-col gap-3"
                    >
                        {({ errors, processing }) => (
                            <>
                                <label className="flex items-start gap-2 text-sm">
                                    <input type="checkbox" name="confirm" value="1" required className="mt-1" />
                                    {method === 'post'
                                        ? 'Replace current access and sign out this person.'
                                        : 'Revoke current access and sign out this person.'}
                                </label>
                                {errors.confirm && (
                                    <p role="alert" className="text-sm text-red-700">
                                        {errors.confirm}
                                    </p>
                                )}
                                <button
                                    disabled={processing}
                                    className="rounded-lg border border-zinc-300 px-4 py-3 text-sm font-medium disabled:opacity-50"
                                >
                                    {method === 'post' ? 'Generate replacement link' : 'Revoke access'}
                                </button>
                            </>
                        )}
                    </Form>
                ))}
            </div>
        </section>
    );
}
