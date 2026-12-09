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
            <main>
                <h1>{name}</h1>
                <ul>
                    {books.map((book) => (
                        <li key={book.id}>
                            <p>{book.title}</p>
                            <p>
                                {book.author} · {new Date(book.discussed_on).toLocaleDateString('tr-TR')}
                            </p>
                            {book.notes && <p>{book.notes}</p>}
                        </li>
                    ))}
                </ul>
            </main>
        </>
    );
}