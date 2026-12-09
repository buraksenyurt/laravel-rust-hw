import { Head, usePage } from '@inertiajs/react';

type Book = {
    id: number;
    title: string;
    author: string;
    discussed_on: string;
    notes: string | null;
};

export default function Index({ books }: { books: Book[] }) {
    const { name } = usePage<{ name: string }>().props;

    return (
        <>
            <Head title="Kitaplar" />
            <main className="mx-auto max-w-2xl p-8">
                <h1 className="mb-6 text-3xl font-semibold">{name}</h1>
                <ul className="flex flex-col gap-4">
                    {books.map((book) => (
                        <li key={book.id} className="rounded-lg border border-black/10 p-4">
                            <p className="text-lg font-medium">{book.title}</p>
                            <p className="text-sm text-gray-600">
                                {book.author} · {new Date(book.discussed_on).toLocaleDateString('tr-TR')}
                            </p>
                            {book.notes && <p className="mt-2 text-sm">{book.notes}</p>}
                        </li>
                    ))}
                </ul>
            </main>
        </>
    );
}
