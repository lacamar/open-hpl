/*
 * Copyright © 2009-2020 Frictional Games
 * 
 * This file is part of Amnesia: The Dark Descent.
 * 
 * Amnesia: The Dark Descent is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version. 

 * Amnesia: The Dark Descent is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 * 
 * You should have received a copy of the GNU General Public License
 * along with Amnesia: The Dark Descent.  If not, see <https://www.gnu.org/licenses/>.
 */

#ifndef HPL_GLSL_SHADER_H
#define HPL_GLSL_SHADER_H

//#include <windows.h>
#include <cstring>
#include <GL/glew.h>

#include "system/SystemTypes.h"
#include "system/String.h"
#include "system/EngineDiagnostics.h"
#include "math/MathTypes.h"
#include "graphics/GPUShader.h"
#include "impl/RustGlRes.h"

namespace hpl {

	class iLowLevelGraphics;

	class cGLSLShader : public iGpuShader
	{
	public:
		cGLSLShader(const tString& asName, eGpuShaderType aType, iLowLevelGraphics *apLowLevelGraphics)
			: iGpuShader(asName, _W(""), aType, eGpuProgramFormat_GLSL), mpLowLevelGraphics(apLowLevelGraphics)
		{
			mlRs = ohpl_glsh_new(aType, &mlHandle);
		}
		~cGLSLShader();

		bool Reload(){ return false; }
		void Unload(){}
		void Destroy(){}

		bool SamplerNeedsTextureUnitSetup(){ return true;}

		tString GetProgramName(){ return msName; }

		bool CreateFromFile(const tWString& asFile, const tString& asEntry="main", bool abPrintInfoIfFail=true)
		{
			tString sPath = cString::To8Char(asFile);
			if(!ohpl_glsh_load(mlRs, sPath.data(), sPath.size()))
			{
				Error("Could not open file %ls\n", asFile.c_str());
				return false;
			}
			SetFullPath(asFile);
			return Build(abPrintInfoIfFail);
		}

		bool CreateFromString(const char *apStringData, const tString& asEntry="main", bool abPrintInfoIfFail=true)
		{
			ohpl_glsh_set_source(mlRs, apStringData, apStringData ? strlen(apStringData) : 0);
			return Build(abPrintInfoIfFail);
		}

		GLuint GetHandle(){ return mlHandle;}

	protected:
		bool Build(bool abPrintInfoIfFail)
		{
			bool bOk = ohpl_glsh_build(mlRs, msName.data(), msName.size(), mShaderType == eGpuShaderType_Vertex);
			size_t lLogLen = 0;
			const unsigned char *pLog = ohpl_glsh_log(mlRs, &lLogLen);
			cEngineDiagnostics::ReportShader(msName, "compile", bOk, tString((const char*)pLog, lLogLen));
			tString sPath = cString::To8Char(GetFullPath());
			ohpl_glsh_report(mlRs, sPath.data(), sPath.size(), msName.data(), msName.size(), bOk, abPrintInfoIfFail, mbDebugInfo);
			return bOk;
		}

		iLowLevelGraphics *mpLowLevelGraphics;

		GLuint mlHandle;
		uint64_t mlRs;
	};
};
#endif // HPL_GLSL_SHADER_H
