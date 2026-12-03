import { Link, usePage } from '@inertiajs/react';
import AccountNav from '../../components/account-nav';

const roleLabels: Record<string, string> = {
    admin: 'Admin',
    betrothed: 'Betrothed',
    chief_attendant: 'Chief attendant',
    wedding_party: 'Wedding party',
    guest: 'Guest',
};

type Account = { id: number; name: string; email: string | null; role: string; access_status: string };
type Props = {
    users: {
        data: Account[];
        total: number;
        current_page: number;
        last_page: number;
        next_page_url: string | null;
        prev_page_url: string | null;
    };
};

export default function Users({ users }: Props) {
    const { status } = usePage<{ status: string | null }>().props;
    return (
        <main className="min-h-screen bg-zinc-50 px-6 py-12 text-zinc-900 sm:px-10">
            <div className="mx-auto max-w-5xl">
                <AccountNav />
                <div className="mt-10 flex flex-wrap items-center justify-between gap-4">
                    <div>
                        <h1 className="text-3xl font-semibold">Users</h1>
                        <p className="mt-2 text-zinc-600">
                            {users.total} accounts · Manage names, contact details and roles.
                        </p>
                    </div>
                    <Link href="/users/create" className="rounded-lg bg-zinc-900 px-4 py-3 text-white">
                        Create user
                    </Link>
                </div>
                {status && (
                    <p role="status" className="mt-5 rounded-lg bg-green-50 p-4 text-green-800">
                        {status}
                    </p>
                )}
                <div className="mt-8 overflow-x-auto rounded-xl border border-zinc-200 bg-white">
                    <table className="w-full text-left text-sm">
                        <caption className="sr-only">User accounts and roles</caption>
                        <thead className="bg-zinc-100">
                            <tr>
                                {['Name', 'Email address', 'Role', 'Access', 'Actions'].map((label) => (
                                    <th key={label} scope="col" className="px-5 py-4 font-medium">
                                        {label}
                                    </th>
                                ))}
                            </tr>
                        </thead>
                        <tbody>
                            {users.data.map((account) => (
                                <tr key={account.id} className="border-t border-zinc-200">
                                    <td className="px-5 py-4 font-medium">{account.name}</td>
                                    <td className="px-5 py-4">{account.email ?? '—'}</td>
                                    <td className="px-5 py-4">{roleLabels[account.role]}</td>
                                    <td className="px-5 py-4">{account.access_status}</td>
                                    <td className="px-5 py-4">
                                        {account.role === 'admin' ? (
                                            <span className="text-zinc-500">Managed via CLI</span>
                                        ) : (
                                            <Link
                                                href={`/users/${account.id}/edit`}
                                                aria-label={`Edit ${account.name}`}
                                                className="underline"
                                            >
                                                Edit
                                            </Link>
                                        )}
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
                <nav aria-label="User pages" className="mt-5 flex items-center gap-5 text-sm">
                    {users.prev_page_url && (
                        <Link href={users.prev_page_url} className="underline">
                            Previous
                        </Link>
                    )}
                    <span>
                        Page {users.current_page} of {users.last_page}
                    </span>
                    {users.next_page_url && (
                        <Link href={users.next_page_url} className="underline">
                            Next
                        </Link>
                    )}
                </nav>
            </div>
        </main>
    );
}
