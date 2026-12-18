import { NextAuthOptions } from 'next-auth';
import CredentialsProvider from 'next-auth/providers/credentials';

export const authOptions: NextAuthOptions = {
  providers: [
    CredentialsProvider({
      name: 'credentials',
      credentials: {
        email: { label: 'Email', type: 'email' },
        password: { label: 'Password', type: 'password' },
      },
      async authorize(credentials) {
        if (!credentials?.email || !credentials?.password) {
          return null;
        }

        // In production, call your API to verify credentials
        // const response = await fetch(`${process.env.API_URL}/auth/login`, {
        //   method: 'POST',
        //   headers: { 'Content-Type': 'application/json' },
        //   body: JSON.stringify({ email: credentials.email, password: credentials.password }),
        // });
        // const data = await response.json();
        // if (response.ok && data.success) {
        //   return { id: data.data.user.id, email: data.data.user.email, name: data.data.user.first_name + ' ' + data.data.user.last_name, role: data.data.user.role };
        // }

        // Mock user for development
        if (credentials.email === 'student@example.com' && credentials.password === 'password') {
          return {
            id: '1',
            email: 'student@example.com',
            name: 'Test Student',
            role: 'Student',
          };
        }

        return null;
      },
    }),
  ],
  callbacks: {
    async jwt({ token, user }) {
      if (user) {
        token.id = user.id;
        token.role = (user as any).role;
      }
      return token;
    },
    async session({ session, token }) {
      if (token) {
        (session as any).user.id = token.id;
        (session as any).user.role = token.role;
      }
      return session;
    },
  },
  pages: {
    signIn: '/auth/login',
    error: '/auth/error',
  },
  session: {
    strategy: 'jwt',
    maxAge: 24 * 60 * 60, // 24 hours
  },
  secret: process.env.NEXTAUTH_SECRET || 'your-secret-key-change-in-production',
};