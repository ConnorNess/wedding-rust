const itemsBySection: Record<string, string[]> = {
    Welcome: ['Names', 'Wedding date + countdown'],
    RSVP: ['Attendance', 'Plus ones', 'Dietary needs', 'Accessibility needs', 'RSVP deadline + countdown'],
    'Wedding Details': ['Ceremony location', 'Reception location', 'Dress code', 'Parking'],
    'Travel and stay': ['Transport', 'Accommodation'],
    Schedule: ['Timetable', 'Guest locations'],
    FAQs: ['Children', 'Gifts'],
    'Gift Information': ['Registry', 'Honeymoon fund', 'Note of no gifts'],
    'Contact page': ['Contact details'],
    'Photo Sharing': ['Post wedding location guests can upload images to'],
    'Guest list': [
        'Contact details',
        'Grouping',
        'Invitation status',
        'RSVP status',
        'Dietary notes',
        'Accessibility notes',
    ],
    'Seating and tables': ['Layout', 'Assign guests to tables', 'Optional algorithm based matching'],
    Checklists: ['Tasks', 'Deadlines', 'Things to check on'],
    Invoices: ['What to pay', 'Has it been paid'],
    'Supplier management': ['Notes of who to contact', 'Can be linked to invoices'],
    'Timetable management': ['What is shared to guests', "What isn't shared to guests"],
    Notifications: ['RSVP updates', 'Deadlines', 'Due invoices'],
};

export default function SectionContent({ title }: { title: string }) {
    return (
        <dl className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
            {(itemsBySection[title] ?? []).map((item) => (
                <div key={item} className="rounded-lg border border-dashed border-zinc-200 p-4">
                    <dt className="text-sm font-medium">{item}</dt>
                    <dd className="mt-2 text-sm text-zinc-400">Not set yet</dd>
                </div>
            ))}
        </dl>
    );
}
