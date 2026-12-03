const sections = [
    {
        title: 'Guest facing',
        cards: [
            'Welcome',
            'RSVP',
            'Wedding Details',
            'Travel and stay',
            'Schedule',
            'FAQs',
            'Gift Information',
            'Contact page',
            'Photo Sharing',
        ],
    },
    {
        title: 'Organizer',
        cards: [
            'Guest list',
            'Seating and tables',
            'Checklists',
            'Invoices',
            'Supplier management',
            'Timetable management',
            'Notifications',
        ],
    },
];

export default function Welcome() {
    return (
        <main className="min-h-screen bg-zinc-50 px-6 py-16 text-zinc-900 sm:px-10">
            <div className="mx-auto max-w-6xl">
                <h1 className="text-4xl font-semibold tracking-tight">App title</h1>

                <div className="mt-10 flex flex-col gap-12">
                    {sections.map((section) => (
                        <section key={section.title}>
                            <h2 className="text-xl font-semibold tracking-tight">{section.title}</h2>

                            <div className="mt-5 grid grid-cols-1 gap-6 sm:grid-cols-2 lg:grid-cols-3">
                                {section.cards.map((title) => (
                                    <article
                                        key={title}
                                        className="h-56 rounded-xl border border-zinc-200 bg-white p-6 shadow-sm"
                                    >
                                        <h3 className="text-lg font-medium">{title}</h3>
                                    </article>
                                ))}
                            </div>
                        </section>
                    ))}
                </div>
            </div>
        </main>
    );
}
