import { Form, Link } from '@inertiajs/react';
import AccountNav from '../../components/account-nav';
import AccessNotice from '../../components/access-notice';

type Account = { id: number; name: string; email: string | null; role: string };
const roles = [
    ['betrothed', 'Betrothed'],
    ['chief_attendant', 'Chief attendant'],
    ['wedding_party', 'Wedding party'],
    ['guest', 'Guest'],
];

export default function UserForm({ account }: { account: Account | null }) {
    const editing = account !== null;
    return (
        <main className="min-h-screen bg-zinc-50 px-6 py-12 text-zinc-900">
            <div className="mx-auto max-w-2xl">
                <AccountNav />
                <h1 className="mt-10 text-3xl font-semibold">{editing ? 'Edit user' : 'Create user'}</h1>
                <p className="mt-3 text-zinc-600">
                    Create a person, then share their personal access or account setup link.
                </p>
                <AccessNotice guest={account?.role === 'guest'} />
                <Form
                    action={editing ? `/users/${account.id}` : '/users'}
                    method={editing ? 'put' : 'post'}
                    className="mt-8 flex flex-col gap-5"
                >
                    {({ errors, processing }) => (
                        <>
                            {[
                                {
                                    name: 'name',
                                    label: 'Name',
                                    type: 'text',
                                    value: account?.name ?? '',
                                    autoComplete: 'name',
                                },
                                {
                                    name: 'email',
                                    label: 'Email address (optional)',
                                    type: 'email',
                                    value: account?.email ?? '',
                                    autoComplete: 'off',
                                },
                            ].map((field) => (
                                <label key={field.name} className="flex flex-col gap-2">
                                    {field.label}
                                    <input
                                        name={field.name}
                                        type={field.type}
                                        defaultValue={field.value}
                                        autoComplete={field.autoComplete}
                                        maxLength={255}
                                        required={field.name === 'name'}
                                        className="rounded-lg border border-zinc-300 bg-white p-3"
                                        aria-invalid={!!errors[field.name]}
                                        aria-describedby={errors[field.name] ? `${field.name}-error` : undefined}
                                    />
                                    {errors[field.name] && (
                                        <span id={`${field.name}-error`} role="alert" className="text-sm text-red-700">
                                            {errors[field.name]}
                                        </span>
                                    )}
                                </label>
                            ))}
                            <label className="flex flex-col gap-2">
                                Role
                                <select
                                    name="role"
                                    defaultValue={account?.role ?? 'guest'}
                                    required
                                    className="rounded-lg border border-zinc-300 bg-white p-3"
                                    aria-invalid={!!errors.role}
                                    aria-describedby={errors.role ? 'role-error' : undefined}
                                >
                                    {roles.map(([value, label]) => (
                                        <option key={value} value={value}>
                                            {label}
                                        </option>
                                    ))}
                                </select>
                                {errors.role && (
                                    <span id="role-error" role="alert" className="text-sm text-red-700">
                                        {errors.role}
                                    </span>
                                )}
                            </label>
                            <div className="flex items-center gap-5">
                                <button
                                    disabled={processing}
                                    className="rounded-lg bg-zinc-900 px-5 py-3 font-medium text-white disabled:opacity-50"
                                >
                                    {processing ? 'Saving…' : editing ? 'Save changes' : 'Create user'}
                                </button>
                                <Link href="/users" className="text-sm underline">
                                    Cancel
                                </Link>
                            </div>
                        </>
                    )}
                </Form>
            </div>
        </main>
    );
}
