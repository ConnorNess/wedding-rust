import { Link } from '@inertiajs/react';
import AccountNav from '../../components/account-nav';
import AccessNotice from '../../components/access-notice';

export default function Access({ account }: { account: { name: string; role: string } }) {
    return (
        <main className="min-h-screen bg-zinc-50 px-6 py-12 text-zinc-900">
            <div className="mx-auto max-w-2xl">
                <AccountNav />
                <h1 className="mt-10 text-3xl font-semibold">Access for {account.name}</h1>
                <AccessNotice guest={account.role === 'guest'} />
                <Link href="/" className="mt-6 inline-block text-sm underline">
                    Continue
                </Link>
            </div>
        </main>
    );
}
